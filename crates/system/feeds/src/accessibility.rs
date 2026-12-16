use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use serde_json::json;
use settings::{Accessibility, Watcher};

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
