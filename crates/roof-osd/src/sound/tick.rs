use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use libpulse_binding::context::Context;
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::stream::{SeekMode, State, Stream};
use libpulse_binding::volume::{Volume, VolumeLinear};
use roof_settings::Snapshot;
use roof_status::pulse::wait;

use super::{sample, theme};

const SOUND: &str = "audio-volume-change";
const CACHED: &str = "roof-osd-volume-change";
const EVENT_SOUNDS: &str = "/org/gnome/desktop/sound/event-sounds";
const FEEDBACK: &str = "/com/lantharos/kestrel/sounds/volume-feedback";
const LOUDNESS: &str = "/com/lantharos/kestrel/sounds/volume";

#[derive(Default)]
pub(super) struct Tick {
    uploaded: Option<PathBuf>,
}

impl Tick {
    pub(super) fn play(
        &mut self,
        mainloop: &mut Mainloop,
        context: &mut Context,
        settings: &Snapshot,
    ) {
        if !settings.flag(EVENT_SOUNDS, true) || !settings.flag(FEEDBACK, true) {
            return;
        }
        let Some(path) = theme::lookup(settings, SOUND) else {
            return;
        };
        if self.uploaded.as_ref() != Some(&path) {
            if !upload(mainloop, context, &path) {
                return;
            }
            self.uploaded = Some(path);
        }
        let loudness = Volume::from(VolumeLinear(settings.number(LOUDNESS, 1.0)));
        let done = Rc::new(Cell::new(false));
        let finished = Rc::clone(&done);
        let operation = context.play_sample(
            CACHED,
            None,
            Some(loudness),
            Some(Box::new(move |_| finished.set(true))),
        );
        wait(mainloop, &operation, &done);
    }
}

fn upload(mainloop: &mut Mainloop, context: &mut Context, path: &std::path::Path) -> bool {
    let Some(sample) = sample::decode(path) else {
        eprintln!("roof-osd: {} isn't a sound it can play", path.display());
        return false;
    };
    let Some(mut stream) = Stream::new(context, CACHED, &sample.spec, None) else {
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
