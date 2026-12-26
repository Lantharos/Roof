use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use feeds::Notifier;
use serde::Serialize;

use super::apps::Who;
use crate::osd::{Chime, Sound};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Device {
    Camera,
    Microphone,
}

/// An app's stream that a camera or microphone feeds.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Capture {
    pub(super) node: u32,
    pub(super) device: Device,
    pub(super) who: Who,
}

/// Something an app shares or records now, as Roof's guard lists it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Share {
    pub(super) id: String,
    pub(super) app: String,
    pub(super) kind: String,
}

/// What's used now, or nothing where it hasn't been listed yet.
#[derive(Default)]
struct State {
    media: Option<Vec<Capture>>,
    shares: Option<Vec<Share>>,
    speech: Option<u32>,
}

enum Watching {
    Started,
    Stopped,
}

/// One row of the privacy indicator: an app and everything it uses.
#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Entry {
    #[serde(flatten)]
    who: Who,
    dictation: bool,
    uses: Vec<&'static str>,
    stops: Vec<String>,
}

#[derive(Clone)]
pub(super) struct Board {
    state: Arc<Mutex<State>>,
    notifier: Notifier,
    sound: Sender<Sound>,
}

impl State {
    fn set_media(&mut self, media: Vec<Capture>) -> Option<Watching> {
        let filming =
            |media: &[Capture]| media.iter().any(|capture| capture.device == Device::Camera);
        let now = filming(&media);
        let before = filming(&self.media.replace(media)?);
        match (before, now) {
            (false, true) => Some(Watching::Started),
            (true, false) => Some(Watching::Stopped),
            _ => None,
        }
    }

    fn set_shares(&mut self, shares: Vec<Share>) -> Option<Watching> {
        let more = |some: &[Share], than: &[Share]| {
            some.iter()
                .any(|share| share.watches() && !than.contains(share))
        };
        let before = self.shares.replace(shares)?;
        let now = self.shares.as_deref().unwrap_or_default();
        if more(now, &before) {
            Some(Watching::Started)
        } else {
            more(&before, now).then_some(Watching::Stopped)
        }
    }
}

impl Share {
    fn watches(&self) -> bool {
        matches!(
            share_use(&self.kind),
            Some("screen" | "control" | "windows")
        )
    }
}

impl Board {
    pub(super) fn new(notifier: Notifier, sound: Sender<Sound>) -> Self {
        let board = Self {
            state: Arc::default(),
            notifier,
            sound,
        };
        board.publish(&State::default());
        board
    }

    pub(super) fn set_media(&self, media: Vec<Capture>) {
        self.change(|state| state.set_media(media));
    }

    pub(super) fn set_shares(&self, shares: Vec<Share>) {
        self.change(|state| state.set_shares(shares));
    }

    pub(super) fn set_speech(&self, speech: Option<u32>) {
        self.change(|state| {
            state.speech = speech;
            None
        });
    }

    fn change(&self, update: impl FnOnce(&mut State) -> Option<Watching>) {
        let mut state = self.state.lock().expect("never poisoned");
        let watching = update(&mut state);
        self.publish(&state);
        drop(state);
        let sound = match watching {
            Some(Watching::Started) => "recording-started",
            Some(Watching::Stopped) => "recording-stopped",
            None => return,
        };
        let _ = self.sound.send(Sound::Chime(Chime::named(sound)));
    }

    fn publish(&self, state: &State) {
        let json = serde_json::to_string(&entries(state)).expect("entries always serialize");
        self.notifier.publish("privacy", json);
    }
}

fn share_use(kind: &str) -> Option<&'static str> {
    match kind {
        "screen" => Some("screen"),
        "control" => Some("control"),
        "windows-see" | "windows-use" | "windows-private" => Some("tandem"),
        "windows-record" => Some("windows"),
        _ => None,
    }
}

fn add(entries: &mut Vec<Entry>, who: Who, dictation: bool, used: &'static str, stop: String) {
    let same = |entry: &&mut Entry| {
        entry.dictation == dictation
            && entry.who.app == who.app
            && entry.who.name == who.name
            && entry.who.verified == who.verified
    };
    match entries.iter_mut().find(same) {
        Some(entry) => {
            if !entry.uses.contains(&used) {
                entry.uses.push(used);
            }
            entry.stops.push(stop);
        }
        None => entries.push(Entry {
            who,
            dictation,
            uses: vec![used],
            stops: vec![stop],
        }),
    }
}

fn entries(state: &State) -> Vec<Entry> {
    let mut entries = Vec::new();
    for capture in state.media.iter().flatten() {
        let dictation = state.speech.is_some() && capture.who.pid == state.speech;
        let used = match capture.device {
            Device::Camera => "camera",
            Device::Microphone => "microphone",
        };
        let who = if dictation {
            Who::app("")
        } else {
            capture.who.clone()
        };
        add(
            &mut entries,
            who,
            dictation,
            used,
            format!("node:{}", capture.node),
        );
    }
    for share in state.shares.iter().flatten() {
        if let Some(used) = share_use(&share.kind) {
            let stop = format!("share:{}", share.id);
            add(&mut entries, Who::app(&share.app), false, used, stop);
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capture(node: u32, device: Device, app: &str, pid: u32) -> Capture {
        Capture {
            node,
            device,
            who: Who {
                pid: Some(pid),
                ..Who::app(app)
            },
        }
    }

    #[test]
    fn dictation_is_named_apart_and_apps_gather_what_they_use() {
        let state = State {
            media: Some(vec![
                capture(40, Device::Camera, "org.meet", 7),
                capture(41, Device::Microphone, "org.meet", 7),
                capture(52, Device::Microphone, "com.lantharos.Speech", 9),
            ]),
            shares: Some(vec![Share {
                id: "live-1".into(),
                app: "org.meet".into(),
                kind: "screen".into(),
            }]),
            speech: Some(9),
        };
        let entries = entries(&state);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].who.app, "org.meet");
        assert_eq!(entries[0].uses, ["camera", "microphone", "screen"]);
        assert_eq!(entries[0].stops, ["node:40", "node:41", "share:live-1"]);
        assert!(entries[1].dictation);
        assert_eq!(entries[1].who.app, "");
        assert_eq!(entries[1].stops, ["node:52"]);
    }
}
