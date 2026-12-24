use std::os::fd::OwnedFd;
use std::thread;
use std::time::Duration;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use settings::{Snapshot, Watcher};

use super::{CUSTOM_ICONS, data_home};

const SETTLE: Duration = Duration::from_secs(2);
const ICON_THEME: &str = "/org/gnome/desktop/interface/icon-theme";
const DEFAULT_ICON_THEME: &str = "Mochi";

pub(super) struct Changes {
    folders: Option<OwnedFd>,
    settings: Option<Watcher>,
    icon_theme: String,
}

impl Changes {
    pub(super) fn new() -> Self {
        Self {
            folders: watch_folders(),
            settings: Watcher::new().ok(),
            icon_theme: icon_theme(&Snapshot::current()),
        }
    }

    pub(super) fn icon_theme(&self) -> &str {
        &self.icon_theme
    }

    pub(super) fn wait(&mut self) -> bool {
        loop {
            let mut fds: Vec<PollFd> = self
                .folders
                .iter()
                .map(|folders| PollFd::new(folders, PollFlags::IN))
                .chain(
                    self.settings
                        .iter()
                        .map(|settings| PollFd::from_borrowed_fd(settings.fd(), PollFlags::IN)),
                )
                .collect();
            if fds.is_empty() || poll(&mut fds, None).is_err() {
                return false;
            }
            let mut ready = fds
                .iter()
                .map(|fd| !fd.revents().is_empty())
                .collect::<Vec<_>>()
                .into_iter();
            if let Some(folders) = &self.folders
                && ready.next() == Some(true)
            {
                settle(folders);
                return true;
            }
            if let Some(settings) = &self.settings
                && ready.next() == Some(true)
            {
                settings.drain();
                let current = icon_theme(&settings.snapshot());
                if current != self.icon_theme {
                    self.icon_theme = current;
                    return true;
                }
            }
        }
    }
}

fn icon_theme(snapshot: &Snapshot) -> String {
    snapshot
        .text(ICON_THEME)
        .unwrap_or_else(|| DEFAULT_ICON_THEME.to_owned())
}

fn watch_folders() -> Option<OwnedFd> {
    let inotify = inotify::init(CreateFlags::CLOEXEC).ok()?;
    let changes = WatchFlags::CREATE
        | WatchFlags::DELETE
        | WatchFlags::MOVED_TO
        | WatchFlags::MOVED_FROM
        | WatchFlags::CLOSE_WRITE;
    for folder in adler_apps::data_folders() {
        let _ = inotify::add_watch(&inotify, folder.join("applications"), changes);
    }
    if let Some(home) = data_home() {
        let _ = inotify::add_watch(&inotify, home.join(CUSTOM_ICONS), changes);
    }
    Some(inotify)
}

fn settle(inotify: &OwnedFd) {
    let mut buffer = [0u8; 4096];
    let _ = rustix::io::read(inotify, &mut buffer);
    thread::sleep(SETTLE);
    while pending(inotify) && rustix::io::read(inotify, &mut buffer).is_ok() {}
}

fn pending(inotify: &OwnedFd) -> bool {
    let mut fds = [PollFd::new(inotify, PollFlags::IN)];
    poll(&mut fds, Some(&Timespec::default())).is_ok_and(|ready| ready > 0)
}
