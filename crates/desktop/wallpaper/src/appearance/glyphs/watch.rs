use std::thread;
use std::time::Duration;

use adler_apps::{AppChanges, AppWatch};
use rustix::event::{PollFd, PollFlags, poll};
use settings::{Snapshot, Watcher};

use super::{CUSTOM_ICONS, data_home};

const SETTLE: Duration = Duration::from_secs(2);
const ICON_THEME: &str = "/org/gnome/desktop/interface/icon-theme";
const DEFAULT_ICON_THEME: &str = "Mochi";

pub(super) struct Changes {
    folders: Option<AppWatch>,
    settings: Option<Watcher>,
    icon_theme: String,
}

impl Changes {
    pub(super) fn new() -> Self {
        Self {
            folders: AppWatch::new(data_home().map(|home| home.join(CUSTOM_ICONS))).ok(),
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
            if let Some(folders) = &mut self.folders
                && ready.next() == Some(true)
            {
                let mut changes = AppChanges::default();
                if folders.drain(&mut changes).is_err() {
                    return false;
                }
                if !changes.is_empty() {
                    thread::sleep(SETTLE);
                    return folders.drain(&mut changes).is_ok();
                }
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
