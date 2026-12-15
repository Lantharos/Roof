use std::os::fd::BorrowedFd;

use crate::{Settings, Watcher};
use adler::{Feed, Update};
use serde_json::json;

pub struct DesktopFeed {
    watcher: Watcher,
    shown: Option<Settings>,
}

impl DesktopFeed {
    pub fn new() -> Result<Self, adler::Error> {
        Ok(Self {
            watcher: Watcher::new()?,
            shown: None,
        })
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
        let update = Update {
            topic: "desktop",
            json: json!({
                "pinned": settings.pinned,
                "start": serde_json::from_str::<serde_json::Value>(&settings.start).ok(),
                "startLook": settings.start_look,
                "pinNewApps": settings.pin_new_apps,
                "knownApps": settings.known_apps,
                "webEngine": settings.web_engine,
                "onlineLookups": settings.online_lookups,
                "emojiRecent": settings.emoji_recent,
                "emojiTone": settings.emoji_tone,
                "twelveHour": settings.twelve_hour,
                "dark": settings.dark,
                "wallpaper": settings.wallpaper,
                "weekStart": settings.week_start,
                "showBanners": settings.show_banners,
                "tileOrder": settings.tile_order,
                "tilesRemoved": settings.tiles_removed,
                "tilesCustomized": settings.tiles_customized,
                "lockMaterial": settings.lock_material,
                "enlargedApps": settings.enlarged_apps,
                "keys": {
                    "start": settings.keys.start,
                    "notifications": settings.keys.notifications,
                    "quick": settings.keys.quick,
                    "search": settings.keys.search,
                    "nextLayout": settings.keys.next_layout,
                    "previousLayout": settings.keys.previous_layout,
                    "switchWindows": settings.keys.switch_windows,
                    "switchWindowsBackward": settings.keys.switch_windows_backward,
                    "switchGroup": settings.keys.switch_group,
                    "switchGroupBackward": settings.keys.switch_group_backward,
                    "closeInSwitcher": settings.keys.close_in_switcher,
                    "clipboard": settings.keys.clipboard,
                    "emoji": settings.keys.emoji,
                },
                "layouts": settings.layouts,
                "layoutNames": settings.layout_names.iter().map(|named| json!({
                    "layout": named.layout,
                    "name": named.name,
                    "short": named.short,
                })).collect::<Vec<_>>(),
                "recentSources": settings.recent_sources,
                "screenKeyboard": settings.screen_keyboard,
            })
            .to_string(),
        };
        self.shown = Some(settings);
        vec![update]
    }
}
