mod blocklist;
pub(crate) mod pipelines;
mod source;
mod watch;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use async_channel::{Receiver, Sender};
use gstreamer as gst;
use gstreamer::prelude::*;

use crate::failure::Failure;
use blocklist::Blocklist;
pub(crate) use source::Area;
use source::Source;
use watch::{FileWatch, REMOVED};

const STOP: &str = "stop";
const MOVED: &str = "The recording was deleted or moved";
const FINISH_TIMEOUT: gst::ClockTime = gst::ClockTime::from_seconds(10);

pub(crate) struct Recorder {
    bus: Option<gst::Bus>,
    cancelled: Arc<AtomicBool>,
    stopped: Receiver<Result<(), Failure>>,
}

pub(crate) struct Started {
    pub(crate) path: PathBuf,
    pub(crate) bus: gst::Bus,
    pub(crate) failures: Receiver<Failure>,
}

pub(crate) struct Starting {
    pub(crate) recorder: Recorder,
    pub(crate) started: Receiver<Result<Started, Failure>>,
}

struct Outcomes {
    started: Sender<Result<Started, Failure>>,
    failed: Sender<Failure>,
    failures: Receiver<Failure>,
    stopped: Sender<Result<(), Failure>>,
}

pub(crate) fn start(area: Area, cursor: bool, stem: PathBuf) -> Starting {
    let (started, starts) = async_channel::bounded(1);
    let (failed, failures) = async_channel::bounded(1);
    let (stopped, stops) = async_channel::bounded(1);
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancelling = cancelled.clone();
    let outcomes = Outcomes {
        started,
        failed,
        failures,
        stopped,
    };
    thread::Builder::new()
        .name("screencast-recorder".into())
        .spawn(move || record(&area, cursor, &stem, &cancelling, outcomes))
        .expect("threads start");
    Starting {
        recorder: Recorder {
            bus: None,
            cancelled,
            stopped: stops,
        },
        started: starts,
    }
}

impl Recorder {
    pub(crate) fn recording(&mut self, bus: gst::Bus) {
        self.bus = Some(bus);
    }

    pub(crate) async fn stop(&self) -> Result<(), Failure> {
        let Some(bus) = &self.bus else {
            self.cancelled.store(true, Ordering::Relaxed);
            return Ok(());
        };
        let _ = bus.post(gst::message::Application::new(gst::Structure::new_empty(
            STOP,
        )));
        self.stopped.recv().await.unwrap_or(Ok(()))
    }
}

struct Running {
    pipeline: gst::Element,
    bus: gst::Bus,
    file: PathBuf,
    created: bool,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

fn record(area: &Area, cursor: bool, stem: &Path, cancelled: &AtomicBool, outcomes: Outcomes) {
    let blocklist = Blocklist::load();
    let initialized = gst::init().map_err(|error| Failure::recorder(error.to_string()));
    let started = initialized
        .and_then(|()| Source::start(area, cursor))
        .and_then(|source| {
            if let Some(folder) = stem.parent() {
                fs::create_dir_all(folder)
                    .map_err(|error| Failure::WriteFailed(error.to_string()))?;
            }
            let running = play(&source, stem, &blocklist)?;
            Ok((source, running))
        });
    let (source, running) = match started {
        Ok(started) => started,
        Err(failure) => {
            blocklist.restore();
            let _ = outcomes.started.send_blocking(Err(failure));
            return;
        }
    };
    if cancelled.load(Ordering::Relaxed) {
        blocklist.restore();
        if running.created {
            let _ = fs::remove_file(&running.file);
        }
        let _ = outcomes
            .started
            .send_blocking(Err(Failure::recorder("Stopped before recording started")));
        return;
    }
    let watch = FileWatch::start(&running.file, running.bus.clone());
    let _ = outcomes.started.send_blocking(Ok(Started {
        path: running.file.clone(),
        bus: running.bus.clone(),
        failures: outcomes.failures,
    }));
    let ended = follow(&running);
    drop(watch);
    drop(running);
    drop(source);
    if !matches!(ended, Ended::Failed(Failure::PipelineError(_))) {
        blocklist.restore();
    }
    match ended {
        Ended::Stopped(result) => {
            let _ = outcomes.stopped.send_blocking(result);
        }
        Ended::Failed(failure) => {
            let _ = outcomes.failed.send_blocking(failure);
        }
    }
}

fn play(source: &Source, stem: &Path, blocklist: &Blocklist) -> Result<Running, Failure> {
    for candidate in pipelines::candidates() {
        if blocklist.crashed_before(candidate.id) {
            continue;
        }
        let file = stem.with_file_name(format!(
            "{}.{}",
            stem.file_name().unwrap_or_default().to_string_lossy(),
            candidate.extension
        ));
        let created = !file.exists();
        let Ok(pipeline) = candidate.launch(&source.serial, &file.to_string_lossy()) else {
            continue;
        };
        blocklist.suspect(candidate.id);
        let bus = pipeline.bus().expect("pipelines have a bus");
        let running = Running {
            pipeline,
            bus,
            file,
            created,
        };
        if running.pipeline.set_state(gst::State::Playing).is_ok() && reached_playing(&running) {
            return Ok(running);
        }
        let file = running.file.clone();
        let created = running.created;
        drop(running);
        if created {
            let _ = fs::remove_file(file);
        }
    }
    Err(Failure::AllPipelinesFailed(
        "All pipelines failed to start".into(),
    ))
}

fn reached_playing(running: &Running) -> bool {
    use gst::MessageType::{Eos, Error, StateChanged};
    while let Some(message) = running
        .bus
        .timed_pop_filtered(None, &[StateChanged, Error, Eos])
    {
        match message.view() {
            gst::MessageView::StateChanged(changed)
                if message.src() == Some(running.pipeline.upcast_ref())
                    && changed.current() == gst::State::Playing =>
            {
                return true;
            }
            gst::MessageView::StateChanged(_) => {}
            _ => return false,
        }
    }
    false
}

enum Ended {
    Stopped(Result<(), Failure>),
    Failed(Failure),
}

fn follow(running: &Running) -> Ended {
    while let Some(message) = running.bus.timed_pop(None) {
        match message.view() {
            gst::MessageView::Application(asked) => {
                match asked.structure().map(|asked| asked.name().as_str()) {
                    Some(STOP) => return Ended::Stopped(finish(running)),
                    Some(REMOVED) => return Ended::Failed(Failure::FileRemoved(MOVED.into())),
                    _ => {}
                }
            }
            gst::MessageView::Error(error) => return Ended::Failed(failure_of(&error.error())),
            gst::MessageView::Eos(_) => {
                return Ended::Failed(Failure::PipelineError("Unexpected EOS message".into()));
            }
            _ => {}
        }
    }
    Ended::Failed(Failure::recorder("The recording ended"))
}

fn finish(running: &Running) -> Result<(), Failure> {
    use gst::MessageType::{Eos, Error};
    running.pipeline.send_event(gst::event::Eos::new());
    let Some(message) = running
        .bus
        .timed_pop_filtered(FINISH_TIMEOUT, &[Eos, Error])
    else {
        return Err(Failure::recorder("Timed out finishing the recording"));
    };
    match message.view() {
        gst::MessageView::Error(error) => Err(failure_of(&error.error())),
        _ if !running.file.exists() => Err(Failure::FileRemoved(MOVED.into())),
        _ => Ok(()),
    }
}

fn failure_of(error: &gst::glib::Error) -> Failure {
    let message = error.message().to_owned();
    if error.matches(gst::ResourceError::NoSpaceLeft) {
        Failure::OutOfDiskSpace(message)
    } else if error.matches(gst::ResourceError::Write) {
        Failure::WriteFailed(message)
    } else {
        Failure::PipelineError(message)
    }
}
