mod account;
mod feed;
mod uri;

pub use account::{Account, Person};
pub use feed::DesktopFeed;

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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub wallpaper: Option<PathBuf>,
    pub pinned: Vec<String>,
    pub start: Option<String>,
    pub twelve_hour: bool,
    pub dark: bool,
}

pub struct Watcher {
    inotify: OwnedFd,
    database: PathBuf,
}

impl Watcher {
    pub fn new() -> Result<Self, adler::Error> {
        let database = config_dir()
            .ok_or("there is no home folder")?
            .join("dconf/user");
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
            return Settings::default();
        };
        let Ok(table) = file.hash_table() else {
            return Settings::default();
        };
        let string = |key: &str| table.get::<String>(key).ok();
        let dark = string(COLOR_SCHEME).as_deref() == Some("prefer-dark");
        let wallpaper = dark
            .then(|| string(PICTURE_DARK))
            .flatten()
            .or_else(|| string(PICTURE))
            .and_then(|picture| uri::to_path(&picture));
        Settings {
            wallpaper,
            pinned: table.get::<Vec<String>>(PINNED).unwrap_or_default(),
            start: string(START),
            twelve_hour: string(CLOCK_FORMAT).as_deref() == Some("12h"),
            dark,
        }
    }
}

fn config_dir() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")))
}
