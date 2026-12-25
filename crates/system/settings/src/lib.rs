mod accelerators;
mod accessibility;
mod account;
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

use std::env;
use std::fs;
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};

use accessibility::{HIGH_CONTRAST, TEXT_SCALE};
use gvdb::read::File;
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};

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
    database: PathBuf,
}

impl Watcher {
    pub fn new() -> io::Result<Self> {
        let database = database().ok_or_else(|| io::Error::other("there is no home folder"))?;
        let folder = database.parent().expect("the database lives in a folder");
        fs::create_dir_all(folder)?;
        let inotify = inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?;
        inotify::add_watch(
            &inotify,
            folder,
            WatchFlags::CLOSE_WRITE | WatchFlags::MOVED_TO | WatchFlags::CREATE,
        )?;
        Ok(Self { inotify, database })
    }

    pub fn fd(&self) -> BorrowedFd<'_> {
        self.inotify.as_fd()
    }

    pub fn drain(&self) {
        let mut buffer = [0u8; 4096];
        while rustix::io::read(&self.inotify, &mut buffer).is_ok_and(|read| read > 0) {}
    }

    pub fn settings(&self) -> Settings {
        let Ok(file) = File::from_file(&self.database) else {
            return Settings::defaults();
        };
        let Ok(table) = file.hash_table() else {
            return Settings::defaults();
        };
        let string = |key: &str| {
            table
                .get::<String>(key)
                .ok()
                .or_else(|| defaults::text(key))
        };
        let xkb = |key: &str| -> Vec<String> {
            table
                .get::<Vec<(String, String)>>(key)
                .unwrap_or_default()
                .into_iter()
                .filter(|(kind, _)| kind == "xkb")
                .map(|(_, layout)| layout)
                .collect()
        };
        let dark = string(COLOR_SCHEME).as_deref() == Some("prefer-dark");
        let wallpaper = string(if dark { PICTURE_DARK } else { PICTURE })
            .and_then(|picture| uri::to_path(&picture));
        let chosen = xkb(INPUT_SOURCES);
        Settings {
            wallpaper,
            wallpaper_focus: table
                .get::<(f64, f64)>(if dark {
                    "/com/lantharos/luft/wallpaper-focus-dark"
                } else {
                    "/com/lantharos/luft/wallpaper-focus"
                })
                .ok(),
            pinned: table
                .get::<Vec<String>>(PINNED)
                .unwrap_or_else(|_| defaults::pinned()),
            start: string(START).unwrap_or_default(),
            start_palette: string("/com/lantharos/luft/gust-look").as_deref() == Some("palette"),
            pin_new: table
                .get::<bool>("/com/lantharos/luft/gust-pin-new-apps")
                .unwrap_or(true),
            known_apps: table
                .get::<Vec<String>>("/com/lantharos/luft/gust-known-apps")
                .unwrap_or_default(),
            online_lookups: table
                .get::<bool>("/com/lantharos/luft/online-lookups")
                .unwrap_or(true),
            emoji_tone: string("/com/lantharos/luft/emoji-skin-tone").unwrap_or_default(),
            emoji_recent: table
                .get::<Vec<String>>("/com/lantharos/luft/emoji-recent")
                .unwrap_or_default(),
            web_engine: string(WEB_ENGINE).unwrap_or_else(|| "duckduckgo".into()),
            twelve_hour: string(CLOCK_FORMAT).as_deref() == Some("12h"),
            orientation_locked: table
                .get::<bool>("/com/lantharos/luft/touchscreen/orientation-lock")
                .unwrap_or(false),
            natural_scroll: table.get::<bool>(NATURAL_SCROLL).unwrap_or(true),
            board: table
                .get::<bool>("/com/lantharos/luft/board")
                .unwrap_or(true),
            show_seconds: table.get::<bool>(CLOCK_SECONDS).unwrap_or(false),
            dark,
            high_contrast: table.get::<bool>(HIGH_CONTRAST).unwrap_or(false),
            text_scale: table.get::<f64>(TEXT_SCALE).unwrap_or(1.0),
            week_start: string(WEEK_START).filter(|start| start != "automatic"),
            last_profile: table
                .get::<String>("/com/lantharos/luft/last-selected-power-profile")
                .unwrap_or_else(|_| "power-saver".into()),
            lock_content: table
                .get::<bool>("/com/lantharos/luft/lock-screen-content")
                .unwrap_or(false),
            show_banners: table.get::<bool>(SHOW_BANNERS).unwrap_or(true),
            tile_order: table.get::<Vec<String>>(TILE_ORDER).unwrap_or_default(),
            tiles_customized: table.get::<Vec<String>>(TILE_ORDER).is_ok()
                || table.get::<Vec<String>>(TILES_REMOVED).is_ok(),
            tiles_removed: table
                .get::<Vec<String>>(TILES_REMOVED)
                .unwrap_or_else(|_| default_removed()),
            lock_look: LockLook::read(
                string,
                |key| table.get::<f64>(key).ok(),
                |key| table.get::<Vec<String>>(key).ok(),
            ),
            keys: Keys::read(string, |key| table.get::<Vec<String>>(key).ok()),
            layout_names: layouts::named(&chosen),
            recent_sources: table
                .get::<Vec<(String, String)>>(RECENT_SOURCES)
                .unwrap_or_default(),
            screen_keyboard: table.get::<bool>(SCREEN_KEYBOARD).unwrap_or(false),
            enlarged_apps: table
                .get::<Vec<String>>(ENLARGED_APPS)
                .unwrap_or_else(|_| default_enlarged()),
            tiling_mode: string("/com/lantharos/luft/window-tiling")
                .unwrap_or_else(|| "off".into()),
            tiling_layout: string("/com/lantharos/luft/tiling-layout")
                .unwrap_or_else(|| "dwindle".into()),
            tiling_gap: string("/com/lantharos/luft/tiling-gaps")
                .unwrap_or_else(|| "medium".into()),
            tiling_new: string("/com/lantharos/luft/tiling-new-windows")
                .unwrap_or_else(|| "beside-focused".into()),
            floating_apps: table
                .get::<Vec<String>>("/com/lantharos/luft/floating-apps")
                .unwrap_or_default(),
            see_through_apps: table
                .get::<Vec<String>>(SEE_THROUGH_APPS)
                .unwrap_or_default(),
            windows_from_workspace: table.get::<bool>(WINDOW_SWITCHER_WORKSPACE).unwrap_or(true),
            group_from_workspace: table.get::<bool>(APP_SWITCHER_WORKSPACE).unwrap_or(false),
            taskbar: Taskbar::read(Some(&table)),
        }
    }
}

impl AsFd for Watcher {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.inotify.as_fd()
    }
}

impl Settings {
    fn defaults() -> Self {
        let dark = defaults::text(COLOR_SCHEME).as_deref() == Some("prefer-dark");
        Self {
            dark,
            text_scale: 1.0,
            wallpaper_focus: None,
            wallpaper: defaults::text(if dark { PICTURE_DARK } else { PICTURE })
                .and_then(|picture| uri::to_path(&picture)),
            pinned: defaults::pinned(),
            start: defaults::text(START).unwrap_or_default(),
            twelve_hour: defaults::text(CLOCK_FORMAT).as_deref() == Some("12h"),
            pin_new: true,
            online_lookups: true,
            tiling_mode: "off".into(),
            orientation_locked: false,
            natural_scroll: true,
            board: true,
            last_profile: "power-saver".into(),
            lock_content: false,
            show_banners: true,
            tiles_removed: default_removed(),
            enlarged_apps: default_enlarged(),
            windows_from_workspace: true,
            keys: Keys::read(|_| None, |_| None),
            ..Self::default()
        }
    }
}

fn default_removed() -> Vec<String> {
    DEFAULT_REMOVED.map(String::from).to_vec()
}

fn default_enlarged() -> Vec<String> {
    DEFAULT_ENLARGED.map(String::from).to_vec()
}

fn database() -> Option<PathBuf> {
    Some(config_dir()?.join("dconf/user"))
}

fn config_dir() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")))
}
