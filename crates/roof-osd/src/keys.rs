use std::os::fd::BorrowedFd;
use std::sync::{Arc, Mutex};

use adler::{Feed, Update};
use roof_settings::{MediaKeys, Watcher};
use serde_json::{Value, json};

const ELSEWHERE: &[&str] = &["search"];
const POWER: &[&str] = &["power", "suspend", "hibernate"];
const DESKTOP_ONLY: &[&str] = &[
    "battery-status",
    "rfkill",
    "rfkill-bluetooth",
    "www",
    "email",
    "calculator",
    "media",
    "home",
    "terminal",
    "control-center",
    "logout",
    "reboot",
    "shutdown",
];
const REPEATING: &[&str] = &[
    "volume-down",
    "volume-up",
    "volume-down-quiet",
    "volume-up-quiet",
    "volume-down-precise",
    "volume-up-precise",
    "previous",
    "next",
    "playback-rewind",
    "playback-forward",
    "playback-repeat",
    "playback-random",
    "keyboard-brightness-up",
    "keyboard-brightness-down",
    "rotate-video-lock",
    "increase-text-size",
    "decrease-text-size",
    "magnifier-zoom-in",
    "magnifier-zoom-out",
];

pub(crate) type Shared = Arc<Mutex<Option<MediaKeys>>>;

pub(crate) struct KeysFeed {
    watcher: Watcher,
    keys: Shared,
}

impl KeysFeed {
    pub(crate) fn new() -> Result<Self, adler::Error> {
        Ok(Self {
            watcher: Watcher::new()?,
            keys: Shared::default(),
        })
    }

    pub(crate) fn shared(&self) -> Shared {
        self.keys.clone()
    }
}

impl Feed for KeysFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.watcher.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.watcher.drain();
        let keys = self.watcher.snapshot().media_keys();
        let mut known = self.keys.lock().expect("never poisoned");
        if known.as_ref() == Some(&keys) {
            return Vec::new();
        }
        let json = bound(&keys).to_string();
        *known = Some(keys);
        vec![Update {
            topic: "keys",
            json,
        }]
    }
}

fn bound(keys: &MediaKeys) -> Value {
    let named = keys
        .bindings
        .iter()
        .filter(|binding| !ELSEWHERE.contains(&binding.name))
        .map(|binding| {
            let name = binding.name;
            let power = POWER.contains(&name);
            json!({
                "name": name,
                "accelerators": binding.accelerators,
                "repeats": REPEATING.contains(&name) || name.starts_with("screen-brightness-"),
                "lockScreen": power || !DESKTOP_ONLY.contains(&name),
                "unmaskable": power,
            })
        });
    let custom = keys.custom.iter().enumerate().map(|(index, shortcut)| {
        json!({
            "name": format!("custom-{index}"),
            "accelerators": [shortcut.binding],
            "repeats": true,
            "lockScreen": false,
            "unmaskable": false,
        })
    });
    Value::Array(named.chain(custom).collect())
}
