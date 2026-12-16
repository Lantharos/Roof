use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;
use tar::{Archive, EntryType};

use super::THEME_FILE;
use super::look::{BACKGROUND, KESTREL, Unreadable, Values};

const FOLDER: &str = "files";
const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MAX_ENTRIES: usize = 10_000;

enum Kind {
    Uri,
    Path,
}

const FILES: [(&str, &str, Kind); 5] = [
    (KESTREL, "wallpaper-shuffle", Kind::Path),
    (BACKGROUND, "picture-uri", Kind::Uri),
    (BACKGROUND, "picture-uri-dark", Kind::Uri),
    (KESTREL, "live-wallpaper", Kind::Uri),
    (KESTREL, "live-wallpaper-dark", Kind::Uri),
];

fn placed(name: &Path, staging: &Path) -> Option<PathBuf> {
    let parts: Vec<&str> = name
        .components()
        .filter(|part| *part != Component::CurDir)
        .map(|part| match part {
            Component::Normal(part) => part.to_str(),
            _ => None,
        })
        .collect::<Option<_>>()?;
    match parts.as_slice() {
        [file] if *file == THEME_FILE => Some(staging.join(THEME_FILE)),
        [folder, file] if *folder == FOLDER && !file.starts_with('.') => {
            Some(staging.join(FOLDER).join(file))
        }
        _ => None,
    }
}

pub(super) fn unpack(archive: &Path, staging: &Path) -> Result<(), adler::Error> {
    let mut archive = Archive::new(io::BufReader::new(fs::File::open(archive)?));
    let mut total = 0;
    for (count, entry) in archive.entries()?.enumerate() {
        let mut entry = entry?;
        total += entry.size();
        if count >= MAX_ENTRIES || total > MAX_BYTES {
            return Err(Unreadable.into());
        }
        match entry.header().entry_type() {
            EntryType::Directory if entry.size() == 0 => continue,
            EntryType::Regular => {}
            _ => return Err(Unreadable.into()),
        }
        let target = placed(&entry.path()?, staging).ok_or(Unreadable)?;
        fs::create_dir_all(target.parent().expect("files go inside the staging folder"))?;
        io::copy(&mut entry, &mut fs::File::create(target)?)?;
    }
    Ok(())
}

fn wallpaper_folder() -> PathBuf {
    let pictures = std::process::Command::new("xdg-user-dir")
        .arg("PICTURES")
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|folder| !folder.is_empty());
    pictures
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_default()
        .join("Wallpapers")
}

fn free_folder(parent: &Path, name: &str) -> PathBuf {
    let base = name.replace('/', "-");
    let base = base.trim().trim_start_matches('.');
    let base = if base.is_empty() { FOLDER } else { base };
    (1..)
        .map(|copy| {
            if copy == 1 {
                parent.join(base)
            } else {
                parent.join(format!("{base} ({copy})"))
            }
        })
        .find(|folder| !folder.exists())
        .expect("some copy number is free")
}

fn stored(path: &Path, kind: &Kind) -> String {
    match kind {
        Kind::Path => path.display().to_string(),
        Kind::Uri => format!("file://{}", escaped(&path.display().to_string())),
    }
}

fn escaped(path: &str) -> String {
    path.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

pub(super) fn settle_wallpapers(
    staging: &Path,
    name: &str,
    settings: &mut Values,
) -> Result<(), adler::Error> {
    let files = staging.join(FOLDER);
    if !files.exists() {
        return Ok(());
    }
    let root = wallpaper_folder();
    fs::create_dir_all(&root)?;
    let folder = free_folder(&root, name);
    fs::create_dir(&folder)?;
    for entry in fs::read_dir(&files)?.flatten() {
        fs::rename(entry.path(), folder.join(entry.file_name()))?;
    }
    for (schema, key, kind) in &FILES {
        let Some(value) = settings
            .get_mut(*schema)
            .and_then(|values| values.get_mut(*key))
        else {
            continue;
        };
        let Some(text) = value.as_str() else { continue };
        if text == FOLDER {
            *value = Value::String(stored(&folder, kind));
        } else if let Some(file) = text.strip_prefix(&format!("{FOLDER}/")) {
            *value = Value::String(stored(&folder.join(file), kind));
        }
    }
    Ok(())
}
