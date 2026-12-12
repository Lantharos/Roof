use std::env;
use std::path::{Path, PathBuf};

use gvdb::read::File;

const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";
const PICTURE: &str = "/org/gnome/desktop/background/picture-uri";
const PICTURE_DARK: &str = "/org/gnome/desktop/background/picture-uri-dark";

fn user_database() -> Option<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")))?;
    Some(config.join("dconf/user"))
}

fn string(file: &File, key: &str) -> Option<String> {
    file.hash_table().ok()?.get::<String>(key).ok()
}

pub(crate) fn wallpaper() -> Option<PathBuf> {
    let file = File::from_file(&user_database()?).ok()?;
    let dark = string(&file, COLOR_SCHEME).as_deref() == Some("prefer-dark");
    let uri = dark
        .then(|| string(&file, PICTURE_DARK))
        .flatten()
        .or_else(|| string(&file, PICTURE))?;
    uri.strip_prefix("file://")
        .map(|path| PathBuf::from(decode(path)))
}

fn decode(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let escaped = (bytes[index] == b'%')
            .then(|| path.get(index + 1..index + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                decoded.push(byte);
                index += 3;
            }
            None => {
                decoded.push(bytes[index]);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}
