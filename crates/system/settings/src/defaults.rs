use std::env;
use std::ffi::{CStr, CString, c_char};
use std::path::PathBuf;
use std::sync::LazyLock;

use gvdb::read::{File, HashTable};
use serde_json::json;
use zvariant::Value;

const DEFAULT_DATA_FOLDERS: &str = "/usr/local/share:/usr/share";
const BACKGROUND: &str = "org.gnome.desktop.background";
const INTERFACE: &str = "org.gnome.desktop.interface";
const KESTREL: &str = "com.lantharos.kestrel";

#[derive(Default)]
struct Defaults {
    light: Option<String>,
    dark: Option<String>,
    color: Option<String>,
    clock: Option<String>,
    start: Option<String>,
    pinned: Option<Vec<String>>,
}

static SCHEMAS: LazyLock<Defaults> = LazyLock::new(Defaults::load);

pub(crate) fn text(key: &str) -> Option<String> {
    match key {
        crate::PICTURE => &SCHEMAS.light,
        crate::PICTURE_DARK => &SCHEMAS.dark,
        crate::COLOR_SCHEME => &SCHEMAS.color,
        crate::CLOCK_FORMAT => &SCHEMAS.clock,
        crate::START => &SCHEMAS.start,
        _ => return None,
    }
    .clone()
}

pub(crate) fn pinned() -> Vec<String> {
    SCHEMAS.pinned.clone().unwrap_or_default()
}

pub fn theme_defaults() -> serde_json::Value {
    json!({
        "scheme": text(crate::COLOR_SCHEME),
        "wallpaper": text(crate::PICTURE),
        "wallpaper-dark": text(crate::PICTURE_DARK),
    })
}

impl Defaults {
    fn load() -> Self {
        let mut settings = Self::default();
        for folder in schema_folders() {
            let Ok(file) = File::from_file(&folder.join("gschemas.compiled")) else {
                continue;
            };
            let Ok(table) = file.hash_table() else {
                continue;
            };
            if let Ok(keys) = table.get_hash_table(BACKGROUND) {
                settings.light = settings.light.or_else(|| value(&keys, "picture-uri"));
                settings.dark = settings.dark.or_else(|| value(&keys, "picture-uri-dark"));
            }
            if let Ok(keys) = table.get_hash_table(INTERFACE) {
                settings.color = settings.color.or_else(|| value(&keys, "color-scheme"));
                settings.clock = settings
                    .clock
                    .or_else(|| value(&keys, "clock-format").map(clock_format));
            }
            if let Ok(keys) = table.get_hash_table(KESTREL) {
                settings.start = settings.start.or_else(|| value(&keys, "gust-layout"));
                settings.pinned = settings.pinned.or_else(|| value(&keys, "favorite-apps"));
            }
        }
        settings
    }
}

fn value<T: for<'a> TryFrom<Value<'a>>>(keys: &HashTable<'_, '_>, key: &str) -> Option<T> {
    let Value::Structure(entry) = keys.get_value(key).ok()? else {
        return None;
    };
    entry.into_fields().into_iter().next()?.try_into().ok()
}

fn clock_format(default: String) -> String {
    unsafe extern "C" {
        fn dgettext(domain: *const c_char, message: *const c_char) -> *const c_char;
    }
    let name = ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .filter_map(env::var_os)
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    let name = CString::new(name.as_encoded_bytes()).unwrap();
    let message = CString::new(format!("'{default}'")).unwrap();
    unsafe {
        let locale = libc::newlocale(libc::LC_MESSAGES_MASK, name.as_ptr(), std::ptr::null_mut());
        if locale.is_null() {
            return default;
        }
        let previous = libc::uselocale(locale);
        let text = dgettext(c"gsettings-desktop-schemas".as_ptr(), message.as_ptr());
        let format = CStr::from_ptr(text)
            .to_string_lossy()
            .trim_matches('\'')
            .to_owned();
        libc::uselocale(previous);
        libc::freelocale(locale);
        format
    }
}

fn schema_folders() -> Vec<PathBuf> {
    let value = env::var_os("XDG_DATA_DIRS")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_DATA_FOLDERS.into());
    let system = env::split_paths(&value).map(|path| path.join("glib-2.0/schemas"));
    env::var_os("GSETTINGS_SCHEMA_DIR")
        .into_iter()
        .map(PathBuf::from)
        .chain(system)
        .collect()
}
