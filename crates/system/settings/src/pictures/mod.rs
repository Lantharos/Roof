mod uri;

use std::fs;
use std::io::Read;
use std::path::Path;

use url::Url;

use crate::Snapshot;

pub use uri::to_path;

const CHOSEN: &str = "/com/lantharos/luft/wallpaper-focus-chosen";
const STILL: &[&str] = &["jpg", "jpeg", "png", "webp", "avif", "jxl", "heic", "heif"];
const LIVE: &[&str] = &["mp4", "webm", "mov", "mkv"];

pub fn live(path: &Path) -> bool {
    extension(path).is_some_and(|ext| LIVE.contains(&ext.as_str()))
}

fn extension(path: &Path) -> Option<String> {
    Some(path.extension()?.to_str()?.to_ascii_lowercase())
}

pub fn supported(path: &Path, videos: bool) -> bool {
    extension(path)
        .is_some_and(|ext| STILL.contains(&ext.as_str()) || videos && LIVE.contains(&ext.as_str()))
}

pub fn in_folder(folder: &Path, videos: bool) -> Vec<String> {
    let mut pictures: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry.file_type().is_ok_and(|kind| kind.is_file())
                && !entry.file_name().as_encoded_bytes().starts_with(b".")
        })
        .map(|entry| entry.path())
        .filter(|path| supported(path, videos))
        .filter_map(|path| Url::from_file_path(path).ok().map(String::from))
        .collect();
    pictures.sort_unstable();
    pictures
}

fn sidecar(uri: &str) -> Option<(f64, f64)> {
    let path = to_path(uri)?.with_extension("json");
    let file = fs::File::open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let data: serde_json::Value = serde_json::from_reader(file.take(64 << 10)).ok()?;
    let [x, y] = data.get("focus")?.as_array()?.as_slice() else {
        return None;
    };
    Some((x.as_f64()?, y.as_f64()?))
}

pub fn focus(snapshot: &Snapshot, uri: &str) -> (f64, f64) {
    snapshot
        .points(CHOSEN)
        .get(uri)
        .copied()
        .or_else(|| sidecar(uri))
        .filter(|(x, y)| (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y))
        .unwrap_or((0.5, 0.5))
}
