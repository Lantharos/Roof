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
        _ => sample(&home, &input),
    }
}

fn desktop(home: &Path) -> PathBuf {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    fs::read_to_string(config.join("user-dirs.dirs"))
        .ok()
        .and_then(|dirs| {
            dirs.lines().find_map(|line| {
                line.strip_prefix("XDG_DESKTOP_DIR=\"")
                    .and_then(|path| path.strip_suffix('"'))
                    .map(|path| PathBuf::from(path.replacen("$HOME", &home.to_string_lossy(), 1)))
            })
        })
        .filter(|dir| dir.is_absolute())
        .unwrap_or_else(|| home.join("Desktop"))
}

fn uri(path: &Path) -> String {
    Url::from_file_path(path)
        .map(String::from)
        .unwrap_or_default()
}

fn files(home: &Path, enabled: bool) -> Value {
    let desktop = desktop(home);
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
                entries.push(json!({"uri":uri(&item),"name":name.to_string_lossy(),"group":group,"modified":meta.mtime(),"kind":kind}));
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
    let mut images: Vec<_> = fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let extension = path
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            matches!(extension.as_str(), "jpg" | "jpeg" | "png" | "webp" | "avif")
        })
        .collect();
    images.sort();
    json!(images)
}

fn sample(home: &Path, kind: &str) -> Value {
    if kind == "storage" {
        return rustix::fs::statvfs(home).map_or(Value::Null, |stat| {
            json!({
                "available":stat.f_bavail * stat.f_frsize,
                "total":stat.f_blocks * stat.f_frsize
            })
        });
    }
    let mut down = 0;
    let mut up = 0;
    let mut devices = Vec::new();
    for line in fs::read_to_string("/proc/net/dev")
        .unwrap_or_default()
        .lines()
    {
        let Some((device, values)) = line.split_once(':') else {
            continue;
        };
        let device = device.trim();
        if device == "lo" {
            continue;
        }
        let mut fields = values.split_whitespace();
        if let (Some(rx), Some(tx)) = (fields.next(), fields.nth(7)) {
            down += rx.parse::<u64>().unwrap_or(0);
            up += tx.parse::<u64>().unwrap_or(0);
            devices.push(device.to_owned());
        }
    }
    json!({"down":down, "up":up,"devices":devices})
}
