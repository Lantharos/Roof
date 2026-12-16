use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use gvdb::read::File;
use serde_json::json;

use crate::Watcher;

const SCREEN_READER: &str = "/org/gnome/desktop/a11y/applications/screen-reader-enabled";
const ZOOM: &str = "/org/gnome/desktop/a11y/applications/screen-magnifier-enabled";
const KEYBOARD: &str = "/org/gnome/desktop/a11y/applications/screen-keyboard-enabled";
const HIGH_CONTRAST: &str = "/org/gnome/desktop/a11y/interface/high-contrast";
const DWELL_CLICK: &str = "/org/gnome/desktop/a11y/mouse/dwell-click-enabled";
const TEXT_SCALE: &str = "/org/gnome/desktop/interface/text-scaling-factor";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Accessibility {
    screen_reader: bool,
    zoom: bool,
    keyboard: bool,
    high_contrast: bool,
    dwell_click: bool,
    larger_text: bool,
}

impl Watcher {
    fn accessibility(&self) -> Accessibility {
        let Ok(file) = File::from_file(&self.database) else {
            return Accessibility::default();
        };
        let Ok(table) = file.hash_table() else {
            return Accessibility::default();
        };
        let enabled = |key: &str| table.get::<bool>(key).unwrap_or(false);
        Accessibility {
            screen_reader: enabled(SCREEN_READER),
            zoom: enabled(ZOOM),
            keyboard: enabled(KEYBOARD),
            high_contrast: enabled(HIGH_CONTRAST),
            dwell_click: enabled(DWELL_CLICK),
            larger_text: table.get::<f64>(TEXT_SCALE).is_ok_and(|scale| scale > 1.0),
        }
    }
}

pub struct AccessibilityFeed {
    watcher: Watcher,
    shown: Option<Accessibility>,
}

impl AccessibilityFeed {
    pub fn new() -> Result<Self, adler::Error> {
        Ok(Self {
            watcher: Watcher::new()?,
            shown: None,
        })
    }
}

impl Feed for AccessibilityFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.watcher.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.watcher.drain();
        let state = self.watcher.accessibility();
        if self.shown == Some(state) {
            return Vec::new();
        }
        self.shown = Some(state);
        vec![Update {
            topic: "accessibility",
            json: json!({
                "screenReader": state.screen_reader,
                "zoom": state.zoom,
                "keyboard": state.keyboard,
                "highContrast": state.high_contrast,
                "dwellClick": state.dwell_click,
                "largerText": state.larger_text,
            })
            .to_string(),
        }]
    }
}
