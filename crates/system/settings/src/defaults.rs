use std::env;
use std::path::PathBuf;
use std::sync::OnceLock;

use gvdb::read::File;
use zvariant::Value;

const DEFAULT_DATA_FOLDERS: &str = "/usr/local/share:/usr/share";
const BACKGROUND: &str = "org.gnome.desktop.background";

/// The light and dark wallpapers the system's schemas give an account that
/// hasn't picked any.
pub(crate) fn wallpapers() -> &'static (Option<String>, Option<String>) {
    static WALLPAPERS: OnceLock<(Option<String>, Option<String>)> = OnceLock::new();
    WALLPAPERS.get_or_init(|| {
        (
            schema_default(BACKGROUND, "picture-uri"),
            schema_default(BACKGROUND, "picture-uri-dark"),
        )
    })
}

fn schema_default(schema: &str, key: &str) -> Option<String> {
    data_folders().into_iter().find_map(|folder| {
        let file = File::from_file(&folder.join("glib-2.0/schemas/gschemas.compiled")).ok()?;
        let table = file.hash_table().ok()?;
        let keys = table.get_hash_table(schema).ok()?;
        let Value::Structure(entry) = keys.get_value(key).ok()? else {
            return None;
        };
        match entry.fields().first()? {
            Value::Str(text) => Some(text.to_string()),
            _ => None,
        }
    })
}

fn data_folders() -> Vec<PathBuf> {
    let value = env::var_os("XDG_DATA_DIRS")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_DATA_FOLDERS.into());
    env::split_paths(&value).collect()
}
