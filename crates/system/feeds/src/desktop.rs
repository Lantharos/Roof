use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use serde_json::json;
use settings::{Settings, Watcher};

pub struct DesktopFeed {
    watcher: Watcher,
    shown: Option<Settings>,
}

impl DesktopFeed {
    pub fn new() -> Result<Self, adler::Error> {
        let watcher = Watcher::new()?;
        if let Err(error) = watcher.follow_layouts() {
            eprintln!("settings: changes to own keyboard layouts won't show: {error}");
        }
        Ok(Self {
            watcher,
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
        let keys = json!({
            "start": settings.keys.start,
            "focusNotification": settings.keys.focus_notification,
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
            "emoji": settings.keys.emoji,
            "clipboard": settings.keys.clipboard,
            "taskView": settings.keys.task_view,
            "cycleWindows": settings.keys.cycle_windows,
            "cycleWindowsBackward": settings.keys.cycle_windows_backward,
            "cycleGroup": settings.keys.cycle_group,
            "cycleGroupBackward": settings.keys.cycle_group_backward,
            "showDesktop": settings.keys.show_desktop,
            "switchMonitor": settings.keys.switch_monitor,
            "switchPanels": settings.keys.switch_panels,
            "switchPanelsBackward": settings.keys.switch_panels_backward,
            "systemMonitor": settings.keys.system_monitor,
            "screenshotUi": settings.keys.screenshot_ui,
            "screenRecordingUi": settings.keys.screen_recording_ui,
            "screenshotWindow": settings.keys.screenshot_window,
            "screenshot": settings.keys.screenshot,
        });
        let update = Update {
            topic: "desktop",
            json: json!({
                "pinned": settings.pinned,
                "start": serde_json::from_str::<serde_json::Value>(&settings.start).ok(),
                "startPalette": settings.start_palette,
                "pinNew": settings.pin_new,
                "knownApps": settings.known_apps,
                "onlineLookups": settings.online_lookups,
                "emojiTone": settings.emoji_tone,
                "emojiRecent": settings.emoji_recent,
                "webEngine": settings.web_engine,
                "orientationLocked": settings.orientation_locked,
                "naturalScroll": settings.natural_scroll,
                "board": settings.board,
                "twelveHour": settings.twelve_hour,
                "showSeconds": settings.show_seconds,
                "dark": settings.dark,
                "highContrast": settings.high_contrast,
                "textScale": settings.text_scale,
                "squareCorners": settings.square_corners,
                "wallpaper": settings.wallpaper,
                "wallpaperFocus": settings.wallpaper_focus,
                "weekStart": settings.week_start,
                "lastProfile": settings.last_profile,
                "lockContent": settings.lock_content,
                "showBanners": settings.show_banners,
                "tileOrder": settings.tile_order,
                "tilesRemoved": settings.tiles_removed,
                "tilesCustomized": settings.tiles_customized,
                "lockLook": settings.lock_look.to_json(),
                "enlargedApps": settings.enlarged_apps,
                "tiling": {
                    "mode": settings.tiling_mode,
                    "layout": settings.tiling_layout,
                    "gap": settings.tiling_gap,
                    "newWindows": settings.tiling_new,
                    "floating": settings.floating_apps,
                    "keys": settings.keys.tiling,
                },
                "seeThroughApps": settings.see_through_apps,
                "windowsFromWorkspace": settings.windows_from_workspace,
                "groupFromWorkspace": settings.group_from_workspace,
                "keys": keys,
                "layoutNames": settings.layout_names.iter().map(|named| json!({
                    "layout": named.layout,
                    "name": named.name,
                    "short": named.short,
                })).collect::<Vec<_>>(),
                "recentSources": settings.recent_sources,
                "screenKeyboard": settings.screen_keyboard,
                "keySounds": settings.key_sounds,
                "taskbar": settings.taskbar.json(),
            })
            .to_string(),
        };
        self.shown = Some(settings);
        vec![update]
    }
}
