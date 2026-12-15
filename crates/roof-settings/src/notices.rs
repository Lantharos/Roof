use gvdb::read::File;

use crate::Watcher;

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
            shown,
            detailed: (read(CONTENT, false) && shown) || own("details-in-lock-screen", false),
        }
    }
}

fn canonical(app: &str) -> String {
    let mut id = String::with_capacity(app.len());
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
