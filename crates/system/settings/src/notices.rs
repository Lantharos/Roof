use gvdb::read::File;

use crate::{Snapshot, Watcher};

const SHOWN: &str = "/org/gnome/desktop/notifications/show-in-lock-screen";
const CONTENT: &str = "/com/lantharos/kestrel/lock-screen-content";
const APPLICATIONS: &str = "/org/gnome/desktop/notifications/application";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockScreenNotice {
    pub shown: bool,
    pub detailed: bool,
}

impl Watcher {
    pub fn lock_screen_notice(&self, app: &str) -> LockScreenNotice {
        let file = File::from_file(&self.database).ok();
        let table = file.as_ref().and_then(|file| file.hash_table().ok());
        let read = |key: &str, fallback: bool| {
            table
                .as_ref()
                .and_then(|table| table.get::<bool>(key).ok())
                .unwrap_or(fallback)
        };
        let id = canonical(app);
        let own = |key: &str, fallback: bool| {
            !id.is_empty() && read(&format!("{APPLICATIONS}/{id}/{key}"), fallback)
        };
        let shown = read(SHOWN, true) && (id.is_empty() || own("show-in-lock-screen", true));
        LockScreenNotice {
            shown: shown && (id.is_empty() || own("enable", true)),
            detailed: (read(CONTENT, false) && shown) || own("details-in-lock-screen", false),
        }
    }
}

fn canonical(app: &str) -> String {
    let mut id = String::with_capacity(app.len());
    let app = app.strip_suffix(".desktop").unwrap_or(app);
    for character in app.to_lowercase().chars() {
        let character = if character.is_ascii_alphanumeric() || character == '-' {
            character
        } else {
            '-'
        };
        if !(character == '-' && id.ends_with('-')) {
            id.push(character);
        }
    }
    id
}

const RULES: &str = "/com/lantharos/kestrel/notifications/application";
const CHILDREN: &str = "/org/gnome/desktop/notifications/application-children";

#[derive(Debug, PartialEq, Eq)]
pub struct NotificationPolicy {
    pub enabled: bool,
    pub banners: bool,
    pub expanded: bool,
    pub during_quiet: String,
    pub keep: bool,
    pub sound: Option<String>,
}

impl NotificationPolicy {
    pub fn affected_by(path: &str) -> bool {
        [APPLICATIONS, RULES]
            .iter()
            .any(|prefix| path.starts_with(prefix) || prefix.starts_with(path))
    }
}

impl Snapshot {
    pub fn notification_policy(&self, app: &str) -> NotificationPolicy {
        let id = canonical(app);
        let flag = |key: &str, default| self.flag(&format!("{APPLICATIONS}/{id}/{key}"), default);
        NotificationPolicy {
            enabled: flag("enable", true),
            banners: flag("show-banners", true),
            expanded: flag("force-expanded", false),
            during_quiet: self
                .text(&format!("{RULES}/{id}/during-do-not-disturb"))
                .unwrap_or_else(|| "urgent".into()),
            keep: self.flag(&format!("{RULES}/{id}/keep-in-list"), true),
            sound: self.text(&format!("{RULES}/{id}/sound")),
        }
    }

    pub fn remember_notifier(&self, app: &str) -> crate::Changes {
        let id = canonical(app);
        let mut children = self.list(CHILDREN).unwrap_or_default();
        if id.is_empty() || children.contains(&id) {
            return crate::Changes::new();
        }
        children.push(id.clone());
        let app = app.strip_suffix(".desktop").unwrap_or(app);
        crate::Changes::from([
            (CHILDREN.to_owned(), Some(children.into())),
            (
                format!("{APPLICATIONS}/{id}/application-id"),
                Some(format!("{app}.desktop").into()),
            ),
        ])
    }
}
