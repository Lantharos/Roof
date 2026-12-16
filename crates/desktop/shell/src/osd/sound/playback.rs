use std::collections::VecDeque;
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::subscribe::{Facility, InterestMaskSet, Operation};
use libpulse_binding::mainloop::standard::IterateResult;

const REMEMBER: Duration = Duration::from_secs(2);
const LEAD: Duration = Duration::from_millis(500);
const WAIT: Duration = Duration::from_millis(150);

pub(crate) struct Origin {
    pub(crate) pid: Option<u32>,
    pub(crate) names: Vec<String>,
}

struct Playback {
    started: Instant,
    lineage: Vec<u32>,
    names: Vec<String>,
}

#[derive(Clone, Default)]
pub(super) struct Playbacks(Arc<Mutex<VecDeque<Playback>>>);

impl Playbacks {
    pub(super) fn follow() -> Self {
        let playbacks = Self::default();
        let followed = playbacks.clone();
        thread::Builder::new()
            .name("osd-playback".into())
            .spawn(move || {
                if let Err(error) = followed.run() {
                    eprintln!("shell: apps' own sounds can't be followed: {error}");
                }
            })
            .expect("threads start");
        playbacks
    }

    pub(super) fn origin_plays(&self, origin: &Origin) -> bool {
        let since = Instant::now() - LEAD;
        if self.played_by(origin, since) {
            return true;
        }
        thread::sleep(WAIT);
        self.played_by(origin, since)
    }

    fn played_by(&self, origin: &Origin, since: Instant) -> bool {
        let names: Vec<String> = origin
            .names
            .iter()
            .map(|name| name.to_lowercase())
            .collect();
        self.0
            .lock()
            .expect("never poisoned")
            .iter()
            .any(|playback| {
                playback.started >= since
                    && (origin
                        .pid
                        .is_some_and(|pid| playback.lineage.contains(&pid))
                        || playback.names.iter().any(|name| names.contains(name)))
            })
    }

    fn run(self) -> Result<(), adler::Error> {
        let (mut mainloop, mut context) =
            status::pulse::connect("Roof playback").ok_or("the sound server isn't there")?;
        let introspect = context.introspect();
        context.set_subscribe_callback(Some(Box::new(move |facility, operation, index| {
            if facility != Some(Facility::SinkInput) || operation != Some(Operation::New) {
                return;
            }
            let started = Instant::now();
            let recent = self.clone();
            introspect.get_sink_input_info(index, move |listed| {
                if let ListResult::Item(input) = listed {
                    let property = |key: &str| input.proplist.get_str(key);
                    let lineage = property("application.process.id")
                        .and_then(|pid| pid.parse().ok())
                        .map(lineage_of)
                        .unwrap_or_default();
                    let names = [
                        "application.id",
                        "application.process.binary",
                        "application.name",
                    ]
                    .into_iter()
                    .filter_map(property)
                    .map(|name| name.to_lowercase())
                    .collect();
                    recent.remember(Playback {
                        started,
                        lineage,
                        names,
                    });
                }
            });
        })));
        context.subscribe(InterestMaskSet::SINK_INPUT, |_| {});
        loop {
            if !matches!(mainloop.iterate(true), IterateResult::Success(_)) {
                return Err("the sound server is gone".into());
            }
        }
    }

    fn remember(&self, playback: Playback) {
        let mut recent = self.0.lock().expect("never poisoned");
        while recent
            .front()
            .is_some_and(|oldest| playback.started.duration_since(oldest.started) > REMEMBER)
        {
            recent.pop_front();
        }
        recent.push_back(playback);
    }
}

fn parent_of(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (_, after_name) = stat.rsplit_once(')')?;
    after_name.split_whitespace().nth(1)?.parse().ok()
}

fn lineage_of(pid: u32) -> Vec<u32> {
    std::iter::successors(Some(pid), |&current| parent_of(current))
        .take_while(|&pid| pid > 1)
        .collect()
}
