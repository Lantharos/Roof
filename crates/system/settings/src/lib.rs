mod accelerators;
mod accessibility;
mod account;
mod databases;
mod dconf;
mod defaults;
mod keys;
mod layouts;
mod lock_look;
mod locking;
mod media_keys;
mod notices;
pub mod pictures;
mod region;
mod snapshot;
mod taskbar;
mod uri;

pub use accelerators::bound as bound_accelerators;
pub use accessibility::Accessibility;
pub use account::Person;
pub use dconf::{Changes, change, remember_sources};
pub use defaults::text as default_text;
pub use keys::Keys;
pub use layouts::LayoutName;
pub use lock_look::LockLook;
pub use locking::Locking;
pub use media_keys::{Binding, CustomShortcut, MediaKeys};
pub use notices::{LockScreenNotice, NotificationPolicy};
pub use snapshot::Snapshot;
pub use taskbar::Taskbar;
pub use uri::to_path;

use std::fs;
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::PathBuf;

use accessibility::{HIGH_CONTRAST, TEXT_SCALE};
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use rustix::io::Errno;

const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";
const CLOCK_FORMAT: &str = "/org/gnome/desktop/interface/clock-format";
const NATURAL_SCROLL: &str = "/org/gnome/desktop/peripherals/touchpad/natural-scroll";
const CLOCK_SECONDS: &str = "/org/gnome/desktop/interface/clock-show-seconds";
const PICTURE: &str = "/org/gnome/desktop/background/picture-uri";
const PICTURE_DARK: &str = "/org/gnome/desktop/background/picture-uri-dark";
const PINNED: &str = "/com/lantharos/luft/favorite-apps";
const START: &str = "/com/lantharos/luft/gust-layout";
const WEB_ENGINE: &str = "/com/lantharos/luft/search-web-engine";
const WEEK_START: &str = "/com/lantharos/luft/week-start";
const SHOW_BANNERS: &str = "/org/gnome/desktop/notifications/show-banners";
const TILE_ORDER: &str = "/com/lantharos/luft/quick-tile-order";
const TILES_REMOVED: &str = "/com/lantharos/luft/quick-tiles-removed";
const INPUT_SOURCES: &str = "/org/gnome/desktop/input-sources/sources";
const RECENT_SOURCES: &str = "/org/gnome/desktop/input-sources/mru-sources";
const SCREEN_KEYBOARD: &str = "/org/gnome/desktop/a11y/applications/screen-keyboard-enabled";
const KEY_SOUNDS: &str = "/com/lantharos/luft/sounds/keyboard";
const DEFAULT_REMOVED: [&str; 3] = ["screenshot", "settings", "lock"];
const ENLARGED_APPS: &str = "/com/lantharos/luft/x11-upscaled-apps";
const DEFAULT_ENLARGED: [&str; 4] = ["XCalc", "XClock", "XEyes", "Xmessage"];
const SEE_THROUGH_APPS: &str = "/com/lantharos/luft/see-through-apps";
const WINDOW_SWITCHER_WORKSPACE: &str =
    "/com/lantharos/luft/window-switcher/current-workspace-only";
const APP_SWITCHER_WORKSPACE: &str = "/com/lantharos/luft/app-switcher/current-workspace-only";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub wallpaper: Option<PathBuf>,
    pub wallpaper_focus: Option<(f64, f64)>,
    pub pinned: Vec<String>,
    pub start: String,
    pub start_palette: bool,
    pub pin_new: bool,
    pub known_apps: Vec<String>,
    pub online_lookups: bool,
    pub emoji_tone: String,
    pub emoji_recent: Vec<String>,
    pub web_engine: String,
    pub twelve_hour: bool,
    pub orientation_locked: bool,
    pub natural_scroll: bool,
    pub board: bool,
    pub show_seconds: bool,
    pub dark: bool,
    pub high_contrast: bool,
    pub text_scale: f64,
    pub week_start: Option<String>,
    pub last_profile: String,
    pub lock_content: bool,
    pub show_banners: bool,
    pub tile_order: Vec<String>,
    pub tiles_removed: Vec<String>,
    pub tiles_customized: bool,
    pub lock_look: LockLook,
    pub keys: Keys,
    pub layout_names: Vec<LayoutName>,
    pub recent_sources: Vec<(String, String)>,
    pub screen_keyboard: bool,
    pub key_sounds: bool,
    pub enlarged_apps: Vec<String>,
    pub tiling_mode: String,
    pub tiling_layout: String,
    pub tiling_gap: String,
    pub tiling_new: String,
    pub floating_apps: Vec<String>,
    pub see_through_apps: Vec<String>,
    pub windows_from_workspace: bool,
    pub group_from_workspace: bool,
    pub taskbar: Taskbar,
}

pub struct Watcher {
    inotify: OwnedFd,
}

impl Watcher {
    pub fn new() -> io::Result<Self> {
        let folder =
            databases::own_folder().ok_or_else(|| io::Error::other("there is no home folder"))?;
        fs::create_dir_all(&folder)?;
        let inotify = inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?;
        inotify::add_watch(&inotify, &folder, WatchFlags::MOVED_TO)?;
        match inotify::add_watch(&inotify, databases::POLICY_FOLDER, WatchFlags::MOVED_TO) {
            Ok(_) | Err(Errno::NOENT) => {}
            Err(error) => return Err(error.into()),
        }
        Ok(Self { inotify })
    }

    /// Also notices when a layout the person made gets another name.
    pub fn follow_layouts(&self) -> io::Result<()> {
        if let Some(folder) = layouts::own_folder() {
            fs::create_dir_all(&folder)?;
            inotify::add_watch(&self.inotify, &folder, WatchFlags::MOVED_TO)?;
        }
        Ok(())
    }

    pub fn fd(&self) -> BorrowedFd<'_> {
        self.inotify.as_fd()
    }

    pub fn drain(&self) {
        let mut buffer = [0u8; 4096];
        while rustix::io::read(&self.inotify, &mut buffer).is_ok_and(|read| read > 0) {}
    }

    pub fn settings(&self) -> Settings {
        Settings::read(&self.snapshot())
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot::current()
    }
}

impl AsFd for Watcher {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.inotify.as_fd()
    }
}

impl Settings {
    fn read(stored: &Snapshot) -> Self {
        let dark = stored.text(COLOR_SCHEME).as_deref() == Some("prefer-dark");
        let chosen: Vec<String> = stored
            .couples(INPUT_SOURCES)
            .into_iter()
            .filter(|(kind, _)| kind == "xkb")
            .map(|(_, layout)| layout)
            .collect();
        let text = |key: &str, fallback: &str| stored.text(key).unwrap_or_else(|| fallback.into());
        let list = |key: &str| stored.list(key).unwrap_or_default();
        Self {
            wallpaper: stored
                .text(if dark { PICTURE_DARK } else { PICTURE })
                .and_then(|picture| uri::to_path(&picture)),
            wallpaper_focus: stored.point(if dark {
                "/com/lantharos/luft/wallpaper-focus-dark"
            } else {
                "/com/lantharos/luft/wallpaper-focus"
            }),
            pinned: stored.list(PINNED).unwrap_or_else(defaults::pinned),
            start: text(START, ""),
            start_palette: text("/com/lantharos/luft/gust-look", "") == "palette",
            pin_new: stored.flag("/com/lantharos/luft/gust-pin-new-apps", true),
            known_apps: list("/com/lantharos/luft/gust-known-apps"),
            online_lookups: stored.flag("/com/lantharos/luft/online-lookups", true),
            emoji_tone: text("/com/lantharos/luft/emoji-skin-tone", ""),
            emoji_recent: list("/com/lantharos/luft/emoji-recent"),
            web_engine: text(WEB_ENGINE, "duckduckgo"),
            twelve_hour: stored.text(CLOCK_FORMAT).as_deref() == Some("12h"),
            orientation_locked: stored
                .flag("/com/lantharos/luft/touchscreen/orientation-lock", false),
            natural_scroll: stored.flag(NATURAL_SCROLL, true),
            board: stored.flag("/com/lantharos/luft/board", true),
            show_seconds: stored.flag(CLOCK_SECONDS, false),
            dark,
            high_contrast: stored.flag(HIGH_CONTRAST, false),
            text_scale: stored.number(TEXT_SCALE, 1.0),
            week_start: stored.text(WEEK_START).filter(|start| start != "automatic"),
            last_profile: text(
                "/com/lantharos/luft/last-selected-power-profile",
                "power-saver",
            ),
            lock_content: stored.flag("/com/lantharos/luft/lock-screen-content", false),
            show_banners: stored.flag(SHOW_BANNERS, true),
            tile_order: list(TILE_ORDER),
            tiles_customized: stored.list(TILE_ORDER).is_some()
                || stored.list(TILES_REMOVED).is_some(),
            tiles_removed: stored.list(TILES_REMOVED).unwrap_or_else(default_removed),
            lock_look: LockLook::read(stored),
            keys: Keys::read(stored),
            layout_names: layouts::named(&chosen),
            recent_sources: stored.couples(RECENT_SOURCES),
            screen_keyboard: stored.flag(SCREEN_KEYBOARD, false),
            key_sounds: stored.flag(KEY_SOUNDS, false),
            enlarged_apps: stored.list(ENLARGED_APPS).unwrap_or_else(default_enlarged),
            tiling_mode: text("/com/lantharos/luft/window-tiling", "off"),
            tiling_layout: text("/com/lantharos/luft/tiling-layout", "dwindle"),
            tiling_gap: text("/com/lantharos/luft/tiling-gaps", "medium"),
            tiling_new: text("/com/lantharos/luft/tiling-new-windows", "beside-focused"),
            floating_apps: list("/com/lantharos/luft/floating-apps"),
            see_through_apps: list(SEE_THROUGH_APPS),
            windows_from_workspace: stored.flag(WINDOW_SWITCHER_WORKSPACE, true),
            group_from_workspace: stored.flag(APP_SWITCHER_WORKSPACE, false),
            taskbar: Taskbar::read(stored),
        }
    }
}

fn default_removed() -> Vec<String> {
    DEFAULT_REMOVED.map(String::from).to_vec()
}

fn default_enlarged() -> Vec<String> {
    DEFAULT_ENLARGED.map(String::from).to_vec()
}
