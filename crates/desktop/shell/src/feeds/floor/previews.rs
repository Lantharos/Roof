use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    thread,
    time::SystemTime,
};

use async_channel::Sender;
use feeds::Notifier;
use image::imageops::FilterType;

use super::super::picture::store_rgba;

const DISPLAY: u32 = 224;

pub(super) struct Previews {
    requested: Sender<Vec<PathBuf>>,
}

impl Previews {
    pub(super) fn start(notifier: Notifier) -> std::io::Result<Self> {
        let (requested, pending) = async_channel::bounded::<Vec<PathBuf>>(1);
        thread::Builder::new()
            .name("shell-wallpaper-previews".into())
            .spawn(move || {
                notifier.publish("theme-defaults", settings::theme_defaults().to_string());
                let mut cache = HashMap::new();
                while let Ok(paths) = pending.recv_blocking() {
                    let mut shown = HashMap::new();
                    if cache.len() > 64 {
                        cache.clear();
                    }
                    for path in paths {
                        if !pending.is_empty() {
                            break;
                        }
                        if let Some(preview) = lookup(&mut cache, &path) {
                            shown.insert(path, preview);
                            notifier.publish(
                                "wallpaper-previews",
                                serde_json::json!(shown).to_string(),
                            );
                        }
                    }
                }
            })?;
        Ok(Self { requested })
    }

    pub(super) fn request(&self, json: &str) -> bool {
        serde_json::from_str(json).is_ok_and(|paths| self.requested.force_send(paths).is_ok())
    }
}

fn lookup(cache: &mut HashMap<PathBuf, (SystemTime, PathBuf)>, path: &Path) -> Option<PathBuf> {
    let source = path.to_str().and_then(settings::to_path);
    let path = source.as_deref().unwrap_or(path);
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let stamp = meta.modified().ok()?;
    if let Some((when, saved)) = cache.get(path)
        && *when == stamp
        && saved.exists()
    {
        return Some(saved.clone());
    }
    let decoded = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    let scaled = decoded
        .resize(DISPLAY * 3, DISPLAY * 3, FilterType::Nearest)
        .thumbnail(DISPLAY, DISPLAY)
        .into_rgba8();
    let preview = store_rgba(scaled.width(), scaled.height(), &scaled)?;
    cache.insert(path.to_owned(), (stamp, preview.clone()));
    Some(preview)
}
