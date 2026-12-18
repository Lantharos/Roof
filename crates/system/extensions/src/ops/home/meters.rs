use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use super::user_dir;

pub(super) fn sample(home: &Path, kind: &str) -> Value {
    match kind {
        "usage" => usage(home),
        "storage" | "drives" => {
            let Some(mut disk) = volume(home) else {
                return Value::Null;
            };
            if kind == "drives" {
                disk["drives"] = Value::Array(drives());
            }
            disk
        }
        _ => counters(kind.strip_prefix("network:").unwrap_or_default()),
    }
}

fn volume(path: &Path) -> Option<Value> {
    let stat = rustix::fs::statvfs(path).ok()?;
    (stat.f_blocks > 0).then(|| {
        json!({
            "name": path.file_name().unwrap_or_default().to_string_lossy(),
            "available":stat.f_bavail * stat.f_frsize,
            "total":stat.f_blocks * stat.f_frsize
        })
    })
}

fn drives() -> Vec<Value> {
    fs::read_to_string("/proc/self/mountinfo")
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let path = line.split_ascii_whitespace().nth(4)?;
            let mount = path
                .strip_prefix("/run/media/")
                .or_else(|| path.strip_prefix("/media/"))
                .or_else(|| path.strip_prefix("/mnt/"))
                .or_else(|| path.strip_prefix("/var/mnt/"))?;
            if mount.is_empty() {
                return None;
            }
            let decoded = path
                .replace("\\040", " ")
                .replace("\\011", "\t")
                .replace("\\012", "\n")
                .replace("\\134", "\\");
            volume(Path::new(&decoded))
        })
        .collect()
}

fn usage(home: &Path) -> Value {
    let mut paths = BTreeMap::from([
        (PathBuf::from("/var/lib/flatpak"), "apps"),
        (home.join(".local/share/flatpak"), "apps"),
        (home.join(".var/app"), "apps"),
    ]);
    for (directory, name, kind) in [
        ("DOCUMENTS", "Documents", "documents"),
        ("PICTURES", "Pictures", "pictures"),
        ("MUSIC", "Music", "music"),
        ("VIDEOS", "Videos", "videos"),
        ("DOWNLOAD", "Downloads", "downloads"),
    ] {
        let path = user_dir(home, &format!("XDG_{directory}_DIR=\""), name);
        if path != home && path != Path::new("/") {
            paths.insert(path, kind);
        }
    }
    paths.retain(|path, _| path.is_dir());
    let mut totals = BTreeMap::new();
    if !paths.is_empty()
        && let Ok(output) = Command::new("du")
            .args([
                "--summarize",
                "--block-size=1",
                "--one-file-system",
                "--null",
                "--",
            ])
            .args(paths.keys())
            .output()
    {
        for line in String::from_utf8_lossy(&output.stdout).split('\0') {
            if let Some((bytes, dir)) = line.split_once('\t')
                && let Ok(bytes) = bytes.parse::<u64>()
                && let Some(kind) = paths.get(Path::new(dir))
            {
                *totals.entry(kind).or_insert(0u64) += bytes;
            }
        }
    }
    json!(totals)
}

fn counters(primary: &str) -> Value {
    let contents = fs::read_to_string("/proc/net/dev").unwrap_or_default();
    for line in contents.lines() {
        let Some((device, values)) = line.split_once(':') else {
            continue;
        };
        let device = device.trim();
        if device == "lo" || !(primary.is_empty() || primary == device) {
            continue;
        }
        let mut fields = values.split_whitespace();
        if let (Some(rx), Some(tx)) = (fields.next(), fields.nth(7)) {
            return json!({"down":rx.parse::<u64>().unwrap_or(0), "up":tx.parse::<u64>().unwrap_or(0), "device":device});
        }
    }
    json!({"up":0,"down":0,"device":""})
}
