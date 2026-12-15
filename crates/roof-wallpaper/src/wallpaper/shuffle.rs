use std::collections::HashMap;
use std::fs;
use std::hash::{BuildHasher, RandomState};
use std::os::fd::OwnedFd;
use std::path::Path;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use futures_lite::StreamExt;
use roof_settings::Snapshot;
use roof_wallpaper::Mode;
use rustix::pipe::{PipeFlags, pipe_with};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};
use zgvariant::Variant;

const FOLDER: &str = "/com/lantharos/kestrel/wallpaper-shuffle";
const EVERY: &str = "/com/lantharos/kestrel/wallpaper-shuffle-every";
const SHUFFLED: &str = "/com/lantharos/kestrel/wallpaper-shuffled";
const CHOSEN: &str = "/com/lantharos/kestrel/wallpaper-focus-chosen";
const EVERY_DEFAULT: u32 = 60;
const PICTURES: [&str; 6] = ["jpg", "jpeg", "png", "webp", "jxl", "avif"];
const VIDEOS: [&str; 4] = ["mp4", "webm", "mkv", "mov"];
const CENTER: (f64, f64) = (0.5, 0.5);

pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
}

fn extension(path: &Path) -> String {
    path.extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn wallpapers_in(folder: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.path())
        .filter(|path| {
            !path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with('.'))
        })
        .filter(|path| {
            let extension = extension(path);
            PICTURES.contains(&extension.as_str()) || VIDEOS.contains(&extension.as_str())
        })
        .map(|path| format!("file://{}", path.display()))
        .collect()
}

fn focus_beside(uri: &str) -> Option<(f64, f64)> {
    let path = Path::new(uri.strip_prefix("file://")?).with_extension("json");
    let sidecar: serde_json::Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let focus = sidecar.get("focus")?.as_array()?;
    let axis = |index: usize| {
        focus
            .get(index)?
            .as_f64()
            .filter(|axis| (0.0..=1.0).contains(axis))
    };
    (focus.len() == 2).then_some((axis(0)?, axis(1)?))
}

pub(crate) struct Shuffle {
    folder: String,
    since: i64,
}

impl Shuffle {
    pub(crate) fn new(snapshot: &Snapshot) -> Self {
        Self {
            folder: snapshot.text(FOLDER).unwrap_or_default(),
            since: 0,
        }
    }

    pub(crate) fn follow(&mut self, snapshot: &Snapshot) {
        let folder = snapshot.text(FOLDER).unwrap_or_default();
        if folder != self.folder {
            self.folder = folder;
            self.since = now();
        }
    }

    pub(crate) fn due(&self, snapshot: &Snapshot) -> Option<i64> {
        if self.folder.is_empty() {
            return None;
        }
        let shuffled = snapshot.time(SHUFFLED);
        if shuffled == Some(0) {
            return Some(0);
        }
        let every = i64::from(snapshot.unsigned(EVERY, EVERY_DEFAULT));
        Some(shuffled.unwrap_or(0).max(self.since) + every * 60)
    }

    pub(crate) fn pick(
        &self,
        snapshot: &Snapshot,
    ) -> HashMap<&'static str, Option<Variant<'static>>> {
        let current = Some(Mode::Light.live(snapshot))
            .filter(|live| !live.is_empty())
            .unwrap_or_else(|| Mode::Light.picture(snapshot));
        let candidates: Vec<String> = wallpapers_in(&self.folder)
            .into_iter()
            .filter(|uri| *uri != current)
            .collect();
        let mut changes = HashMap::from([(SHUFFLED, Some(Variant::from(now())))]);
        if candidates.is_empty() {
            return changes;
        }
        let index = RandomState::new().hash_one(now()) as usize % candidates.len();
        let uri = candidates[index].clone();
        let focus = snapshot
            .points(CHOSEN)
            .get(&uri)
            .copied()
            .or_else(|| focus_beside(&uri))
            .unwrap_or(CENTER);
        let live = VIDEOS.contains(&extension(Path::new(&uri)).as_str());
        for mode in Mode::ALL {
            changes.insert(mode.focus_key(), Some(Variant::from(focus)));
            let key = if live {
                mode.live_key()
            } else {
                mode.picture_key()
            };
            changes.insert(key, Some(Variant::from(uri.clone())));
        }
        changes
    }
}

pub(crate) fn follow_wakeups() -> std::io::Result<OwnedFd> {
    let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
    thread::Builder::new()
        .name("roof-wallpaper-sleep".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(watch(&wake)) {
                eprintln!("roof-wallpaper: waking from sleep can't be followed: {error}");
            }
        })?;
    Ok(woken)
}

async fn watch(wake: &OwnedFd) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.login1")
        .interface("org.freedesktop.login1.Manager")
        .member("PrepareForSleep")
        .build()?;
    let mut signals = MessageStream::for_match_rule(rule, &bus, None).await?;
    while let Some(signal) = signals.next().await {
        if !signal?.body().deserialize::<bool>()? {
            let _ = rustix::io::write(wake, &[1]);
        }
    }
    Ok(())
}
