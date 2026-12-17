use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use libpulse_binding::context::Context;
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::stream::{SeekMode, State, Stream};
use libpulse_binding::volume::{Volume, VolumeLinear};
use settings::Snapshot;
use status::pulse::wait;

use super::{sample, theme};

const EVENT_SOUNDS: &str = "/org/gnome/desktop/sound/event-sounds";
const FEEDBACK: &str = "/com/lantharos/kestrel/sounds/volume-feedback";
const RECORDING: &str = "/com/lantharos/kestrel/sounds/recording";
const NOTIFICATIONS: &str = "/com/lantharos/kestrel/sounds/notifications";
const SCREENSHOTS: &str = "/com/lantharos/kestrel/sounds/screenshots";
const LOUDNESS: &str = "/com/lantharos/kestrel/sounds/volume";
const AUDIBLE_BELL: &str = "/org/gnome/desktop/wm/preferences/audible-bell";

#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Chime {
    Volume,
    RecordingStarted,
    RecordingStopped,
    Bell,
    Screenshot,
    Warning,
    Notification(String),
    Named(String),
    Preview(String),
}

impl Chime {
    fn name(&self) -> &str {
        match self {
            Self::Volume => "audio-volume-change",
            Self::RecordingStarted => "recording-started",
            Self::RecordingStopped => "recording-stopped",
            Self::Bell => "dialog-error",
            Self::Screenshot => "screen-capture",
            Self::Warning => "dialog-warning",
            Self::Notification(sound) | Self::Preview(sound) | Self::Named(sound) => sound,
        }
    }

    fn cached(&self) -> String {
        format!(
            "roof-{}",
            self.name().trim_start_matches('/').replace('/', "-")
        )
    }

    fn path(&self, settings: &Snapshot) -> Option<PathBuf> {
        let name = self.name();
        if name.starts_with('/') {
            return Some(PathBuf::from(name));
        }
        theme::lookup(settings, name)
    }

    fn allowed(&self, settings: &Snapshot) -> bool {
        let category = match self {
            Self::Volume => FEEDBACK,
            Self::RecordingStarted | Self::RecordingStopped => RECORDING,
            Self::Bell => AUDIBLE_BELL,
            Self::Screenshot => SCREENSHOTS,
            Self::Warning => EVENT_SOUNDS,
            Self::Notification(_) => NOTIFICATIONS,
            Self::Preview(_) => return true,
            Self::Named(name) => match name.as_str() {
                "message-new-email" | "message-new-instant" | "dialog-information" => NOTIFICATIONS,
                "device-added" | "device-removed" | "power-plug" | "battery-low" => {
                    "/com/lantharos/kestrel/sounds/devices"
                }
                "desktop-login" => "/com/lantharos/kestrel/sounds/sign-in",
                "keyboard-tap" | "keyboard-tap-delete" | "keyboard-tap-space" => {
                    return settings.flag(EVENT_SOUNDS, true)
                        && settings.flag("/com/lantharos/kestrel/sounds/keyboard", false);
                }
                "screen-capture" => SCREENSHOTS,
                "audio-volume-change" => FEEDBACK,
                "recording-started" | "recording-stopped" => RECORDING,
                _ => EVENT_SOUNDS,
            },
        };
        settings.flag(EVENT_SOUNDS, true) && settings.flag(category, true)
    }
}

#[derive(Default)]
pub(super) struct Chimes {
    uploaded: HashMap<String, PathBuf>,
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
        let Some(path) = chime.path(settings) else {
            return;
        };
        let cached = chime.cached();
        if self.uploaded.get(&cached) != Some(&path) {
            if !upload(mainloop, context, &cached, &path) {
                return;
            }
            self.uploaded.insert(cached.clone(), path);
        }
        let loudness = Volume::from(VolumeLinear(settings.number(LOUDNESS, 1.0)));
        let done = Rc::new(Cell::new(false));
        let finished = Rc::clone(&done);
        let operation = context.play_sample(
            &cached,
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
    let Ok(sample) = sample::decode(path) else {
        eprintln!("shell: {} isn't a sound it can play", path.display());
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
