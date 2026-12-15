mod accessibility;
mod account;
mod feed;
mod keys;
mod layouts;
mod locking;
mod media_keys;
mod notices;
mod recent;
mod snapshot;
mod uri;

pub use accessibility::AccessibilityFeed;
pub use account::{Account, Person};
pub use feed::DesktopFeed;
pub use keys::Keys;
pub use layouts::LayoutName;
pub use locking::Locking;
pub use media_keys::{Binding, CustomShortcut, MediaKeys};
pub use notices::LockScreenNotice;
pub use recent::remember_sources;
pub use snapshot::Snapshot;

use std::env;
use std::fs;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};

use gvdb::read::File;
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};

const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";
const CLOCK_FORMAT: &str = "/org/gnome/desktop/interface/clock-format";
const PICTURE: &str = "/org/gnome/desktop/background/picture-uri";
const PICTURE_DARK: &str = "/org/gnome/desktop/background/picture-uri-dark";
const PINNED: &str = "/com/lantharos/kestrel/favorite-apps";
const START: &str = "/com/lantharos/kestrel/gust-layout";
const START_LOOK: &str = "/com/lantharos/kestrel/gust-look";
const PIN_NEW_APPS: &str = "/com/lantharos/kestrel/gust-pin-new-apps";
const KNOWN_APPS: &str = "/com/lantharos/kestrel/gust-known-apps";
const WEB_ENGINE: &str = "/com/lantharos/kestrel/search-web-engine";
const ONLINE_LOOKUPS: &str = "/com/lantharos/kestrel/online-lookups";
const EMOJI_RECENT: &str = "/com/lantharos/kestrel/emoji-recent";
const EMOJI_TONE: &str = "/com/lantharos/kestrel/emoji-skin-tone";
const DEFAULT_START: &str = r#"{"items":["net.imput.helium.desktop","com.lantharos.rover.desktop","com.lantharos.mailman.desktop","com.lantharos.draft.desktop","com.lantharos.magpie.desktop","com.lantharos.terminal.desktop","com.lantharos.schelf.desktop","com.lantharos.settings.desktop"],"folders":{}}"#;
const WEEK_START: &str = "/com/lantharos/kestrel/week-start";
const SHOW_BANNERS: &str = "/org/gnome/desktop/notifications/show-banners";
const LOCK_MATERIAL: &str = "/com/lantharos/kestrel/lock-screen-material";
const TILE_ORDER: &str = "/com/lantharos/kestrel/quick-tile-order";
const TILES_REMOVED: &str = "/com/lantharos/kestrel/quick-tiles-removed";
const INPUT_SOURCES: &str = "/org/gnome/desktop/input-sources/sources";
const RECENT_SOURCES: &str = "/org/gnome/desktop/input-sources/mru-sources";
const SCREEN_KEYBOARD: &str = "/org/gnome/desktop/a11y/applications/screen-keyboard-enabled";
const DEFAULT_REMOVED: [&str; 3] = ["screenshot", "settings", "lock"];
const ENLARGED_APPS: &str = "/com/lantharos/kestrel/x11-upscaled-apps";
const DEFAULT_ENLARGED: [&str; 4] = ["XCalc", "XClock", "XEyes", "Xmessage"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub wallpaper: Option<PathBuf>,
    pub pinned: Vec<String>,
    pub start: String,
    pub start_look: String,
    pub pin_new_apps: bool,
    pub known_apps: Vec<String>,
    pub web_engine: String,
    pub online_lookups: bool,
    pub emoji_recent: Vec<String>,
    pub emoji_tone: String,
    pub twelve_hour: bool,
    pub dark: bool,
    pub week_start: Option<String>,
    pub show_banners: bool,
    pub tile_order: Vec<String>,
    pub tiles_removed: Vec<String>,
    pub tiles_customized: bool,
    pub lock_material: String,
    pub keys: Keys,
    pub layouts: Vec<String>,
    pub layout_names: Vec<LayoutName>,
    pub recent_sources: Vec<(String, String)>,
    pub screen_keyboard: bool,
    pub enlarged_apps: Vec<String>,
}

pub struct Watcher {
    inotify: OwnedFd,
    database: PathBuf,
}

impl Watcher {
    pub fn new() -> Result<Self, adler::Error> {
        let database = database().ok_or("there is no home folder")?;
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
        let string = |key: &str| table.get::<String>(key).ok();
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
        let wallpaper = dark
            .then(|| string(PICTURE_DARK))
            .flatten()
            .or_else(|| string(PICTURE))
            .and_then(|picture| uri::to_path(&picture));
        let chosen = xkb(INPUT_SOURCES);
        Settings {
            wallpaper,
            pinned: table.get::<Vec<String>>(PINNED).unwrap_or_default(),
            start: string(START).unwrap_or_else(|| DEFAULT_START.into()),
            start_look: string(START_LOOK).unwrap_or_else(|| "panel".into()),
            pin_new_apps: table.get::<bool>(PIN_NEW_APPS).unwrap_or(true),
            known_apps: table.get::<Vec<String>>(KNOWN_APPS).unwrap_or_default(),
            web_engine: string(WEB_ENGINE).unwrap_or_else(|| "duckduckgo".into()),
            online_lookups: table.get::<bool>(ONLINE_LOOKUPS).unwrap_or(true),
            emoji_recent: table.get::<Vec<String>>(EMOJI_RECENT).unwrap_or_default(),
            emoji_tone: string(EMOJI_TONE).unwrap_or_else(|| "none".into()),
            twelve_hour: string(CLOCK_FORMAT).as_deref() == Some("12h"),
            dark,
            week_start: string(WEEK_START).filter(|start| start != "automatic"),
            show_banners: table.get::<bool>(SHOW_BANNERS).unwrap_or(true),
            tile_order: table.get::<Vec<String>>(TILE_ORDER).unwrap_or_default(),
            tiles_customized: table.get::<Vec<String>>(TILE_ORDER).is_ok()
                || table.get::<Vec<String>>(TILES_REMOVED).is_ok(),
            tiles_removed: table
                .get::<Vec<String>>(TILES_REMOVED)
                .unwrap_or_else(|_| default_removed()),
            lock_material: string(LOCK_MATERIAL).unwrap_or_else(default_material),
            keys: Keys::read(string, |key| table.get::<Vec<String>>(key).ok()),
            layout_names: layouts::named(&chosen),
            layouts: chosen,
            recent_sources: table
                .get::<Vec<(String, String)>>(RECENT_SOURCES)
                .unwrap_or_default(),
            screen_keyboard: table.get::<bool>(SCREEN_KEYBOARD).unwrap_or(false),
            enlarged_apps: table
                .get::<Vec<String>>(ENLARGED_APPS)
                .unwrap_or_else(|_| default_enlarged()),
        }
    }
}

impl Settings {
    fn defaults() -> Self {
        Self {
            start: DEFAULT_START.into(),
            start_look: "panel".into(),
            pin_new_apps: true,
            web_engine: "duckduckgo".into(),
            online_lookups: true,
            emoji_tone: "none".into(),
            show_banners: true,
            tiles_removed: default_removed(),
            lock_material: default_material(),
            enlarged_apps: default_enlarged(),
            keys: Keys::read(|_| None, |_| None),
            ..Self::default()
        }
    }
}

fn default_material() -> String {
    "frosted".into()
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
