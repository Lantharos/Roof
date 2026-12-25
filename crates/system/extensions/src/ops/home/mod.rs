mod look;
mod meters;

use std::env;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use url::Url;

pub fn read(op: &str, input: String) -> Value {
    let home = PathBuf::from(env::var_os("HOME").expect("a session has a home"));
    match op {
        "desktopFiles" => files(&home, input == "enabled"),
        "desktopPhotos" => photos(&input),
        _ => meters::sample(&home, &input),
    }
}

fn user_dir(home: &Path, key: &str, initial: &str) -> PathBuf {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    fs::read_to_string(config.join("user-dirs.dirs"))
        .ok()
        .and_then(|dirs| {
            dirs.lines().find_map(|line| {
                line.strip_prefix(key)
                    .and_then(|path| path.strip_suffix('"'))
                    .map(|path| PathBuf::from(path.replacen("$HOME", &home.to_string_lossy(), 1)))
            })
        })
        .filter(|dir| dir.is_absolute())
        .unwrap_or_else(|| home.join(initial))
}

fn uri(path: &Path) -> String {
    Url::from_file_path(path)
        .map(String::from)
        .unwrap_or_default()
}

fn files(home: &Path, enabled: bool) -> Value {
    let desktop = user_dir(home, "XDG_DESKTOP_DIR=\"", "Desktop");
    let drives = Path::new("/run/media").join(env::var_os("USER").unwrap_or_default());
    let networks = PathBuf::from(env::var_os("XDG_RUNTIME_DIR").unwrap_or_default()).join("gvfs");
    let mut entries = Vec::new();
    let mut folders = Vec::new();
    if enabled && desktop != home {
        for (path, group) in [
            (&desktop, "files"),
            (&drives, "drives"),
            (&networks, "network"),
        ] {
            let Ok(children) = fs::read_dir(path) else {
                if let Some(parent) = path.parent().filter(|parent| parent.is_dir()) {
                    folders.push(parent);
                }
                continue;
            };
            folders.push(path);
            for entry in children.flatten() {
                let name = entry.file_name();
                if name.as_encoded_bytes().starts_with(b".") {
                    continue;
                }
                let Ok(meta) = entry.metadata() else { continue };
                let item = entry.path();
                let kind = if meta.is_dir() {
                    "folder".to_owned()
                } else {
                    item.extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase()
                };
                let look = if meta.is_file() {
                    look::of(&item)
                } else {
                    Default::default()
                };
                entries.push(json!({"uri":uri(&item),"name":name.to_string_lossy(),"group":group,"modified":meta.mtime(),"kind":kind,"symbols":look.symbols,"thumbnail":look.thumbnail}));
            }
        }
    }
    json!({"home":uri(home),"folder":(desktop != home).then(||uri(&desktop)),"entries":entries,"watch":folders})
}

fn photos(input: &str) -> Value {
    let path = Url::parse(input)
        .ok()
        .and_then(|url| url.to_file_path().ok())
        .unwrap_or_else(|| PathBuf::from(input));
    if path.is_file() {
        return json!([path]);
    }
    json!(
        settings::pictures::in_folder(&path, false)
            .iter()
            .filter_map(|uri| settings::to_path(uri))
            .collect::<Vec<_>>()
    )
}
