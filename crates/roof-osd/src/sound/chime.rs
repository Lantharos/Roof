use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use libpulse_binding::context::Context;
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::stream::{SeekMode, State, Stream};
use libpulse_binding::volume::{Volume, VolumeLinear};
use roof_settings::Snapshot;
use roof_status::pulse::wait;

use super::{sample, theme};

const EVENT_SOUNDS: &str = "/org/gnome/desktop/sound/event-sounds";
const FEEDBACK: &str = "/com/lantharos/kestrel/sounds/volume-feedback";
const RECORDING: &str = "/com/lantharos/kestrel/sounds/recording";
const LOUDNESS: &str = "/com/lantharos/kestrel/sounds/volume";

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Chime {
    Volume,
    RecordingStarted,
    RecordingStopped,
}

impl Chime {
    fn name(self) -> &'static str {
        match self {
            Self::Volume => "audio-volume-change",
            Self::RecordingStarted => "recording-started",
            Self::RecordingStopped => "recording-stopped",
        }
    }

    fn cached(self) -> &'static str {
        match self {
            Self::Volume => "roof-osd-volume-change",
            Self::RecordingStarted => "roof-osd-recording-started",
            Self::RecordingStopped => "roof-osd-recording-stopped",
        }
    }

    fn allowed(self, settings: &Snapshot) -> bool {
        let category = match self {
            Self::Volume => FEEDBACK,
            Self::RecordingStarted | Self::RecordingStopped => RECORDING,
        };
        settings.flag(EVENT_SOUNDS, true) && settings.flag(category, true)
    }
}

#[derive(Default)]
pub(super) struct Chimes {
    uploaded: HashMap<Chime, PathBuf>,
}

impl Chimes {
    pub(super) fn play(
        &mut self,
        mainloop: &mut Mainloop,
        context: &mut Context,
        settings: &Snapshot,
        chime: Chime,
    ) {
        if !chime.allowed(settings) {
            return;
        }
        let Some(path) = theme::lookup(settings, chime.name()) else {
            return;
        };
        if self.uploaded.get(&chime) != Some(&path) {
            if !upload(mainloop, context, chime.cached(), &path) {
                return;
            }
            self.uploaded.insert(chime, path);
        }
        let loudness = Volume::from(VolumeLinear(settings.number(LOUDNESS, 1.0)));
        let done = Rc::new(Cell::new(false));
        let finished = Rc::clone(&done);
        let operation = context.play_sample(
            chime.cached(),
            None,
            Some(loudness),
            Some(Box::new(move |_| finished.set(true))),
        );
        wait(mainloop, &operation, &done);
    }
}

fn upload(
    mainloop: &mut Mainloop,
    context: &mut Context,
    cached: &str,
    path: &std::path::Path,
) -> bool {
    let Some(sample) = sample::decode(path) else {
        eprintln!("roof-osd: {} isn't a sound it can play", path.display());
        return false;
    };
    let Some(mut stream) = Stream::new(context, cached, &sample.spec, None) else {
        return false;
    };
    if stream.connect_upload(sample.bytes.len()).is_err() || !reach(mainloop, &stream, State::Ready)
    {
        return false;
    }
    stream
        .write(&sample.bytes, None, 0, SeekMode::Relative)
        .is_ok()
        && stream.finish_upload().is_ok()
        && reach(mainloop, &stream, State::Terminated)
}

fn reach(mainloop: &mut Mainloop, stream: &Stream, wanted: State) -> bool {
    loop {
        let state = stream.get_state();
        if state == wanted {
            return true;
        }
        if matches!(state, State::Failed | State::Terminated) {
            return false;
        }
        if !matches!(mainloop.iterate(true), IterateResult::Success(_)) {
            return false;
        }
    }
}
