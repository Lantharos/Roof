use std::os::fd::BorrowedFd;
use std::path::PathBuf;

use crate::{Settings, Watcher, tint};
use adler::{Feed, Update};
use serde_json::json;

pub struct DesktopFeed {
    watcher: Watcher,
    shown: Option<Settings>,
    tinted: Option<(PathBuf, String)>,
}

impl DesktopFeed {
    pub fn new() -> Result<Self, adler::Error> {
        Ok(Self {
            watcher: Watcher::new()?,
            shown: None,
            tinted: None,
        })
    }

    fn tint(&mut self, wallpaper: Option<&PathBuf>) -> Option<String> {
        let wallpaper = wallpaper?;
        if let Some((path, tint)) = &self.tinted
            && path == wallpaper
        {
            return Some(tint.clone());
        }
        let tint = tint::of(wallpaper)?;
        self.tinted = Some((wallpaper.clone(), tint.clone()));
        Some(tint)
    }
}

impl Feed for DesktopFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.watcher.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.watcher.drain();
        let settings = self.watcher.settings();
        if self.shown.as_ref() == Some(&settings) {
            return Vec::new();
        }
        let tint = self.tint(settings.wallpaper.as_ref());
        let update = Update {
            topic: "desktop",
            json: json!({
                "pinned": settings.pinned,
                "start": settings.start.as_deref().and_then(|layout| serde_json::from_str::<serde_json::Value>(layout).ok()),
                "twelveHour": settings.twelve_hour,
                "dark": settings.dark,
                "tint": tint,
            })
            .to_string(),
        };
        self.shown = Some(settings);
        vec![update]
    }
}
