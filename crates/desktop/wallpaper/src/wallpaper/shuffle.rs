use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::os::fd::OwnedFd;
use std::path::Path;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use futures_lite::StreamExt;
use rustix::pipe::{PipeFlags, pipe_with};
use settings::{Snapshot, pictures};
use wallpaper::Mode;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};
use zgvariant::Variant;

const FOLDER: &str = "/com/lantharos/kestrel/wallpaper-shuffle";
const EVERY: &str = "/com/lantharos/kestrel/wallpaper-shuffle-every";
const SHUFFLED: &str = "/com/lantharos/kestrel/wallpaper-shuffled";
const EVERY_DEFAULT: u32 = 60;

pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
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
        if shuffled == Some(0) && self.since == 0 {
            return Some(0);
        }
        let every = i64::from(snapshot.unsigned(EVERY, EVERY_DEFAULT).max(1));
        Some(shuffled.unwrap_or(0).max(self.since) + every * 60)
    }

    pub(crate) fn pick(
        &mut self,
        snapshot: &Snapshot,
    ) -> HashMap<&'static str, Option<Variant<'static>>> {
        let now = now();
        self.since = now;
        let current = Some(Mode::Light.live(snapshot))
            .filter(|live| !live.is_empty())
            .unwrap_or_else(|| Mode::Light.picture(snapshot));
        let candidates: Vec<String> = pictures::in_folder(Path::new(&self.folder), true)
            .into_iter()
            .filter(|uri| *uri != current)
            .collect();
        let mut changes = HashMap::from([(SHUFFLED, Some(Variant::from(now)))]);
        if candidates.is_empty() {
            return changes;
        }
        let index = RandomState::new().hash_one(now) as usize % candidates.len();
        let uri = candidates[index].clone();
        let focus = pictures::focus(snapshot, &uri);
        let live = pictures::live(Path::new(&uri));
        for mode in Mode::ALL {
            changes.insert(mode.focus_key(), Some(Variant::from(focus)));
            let key = if live {
                mode.live_key()
            } else {
                changes.insert(mode.live_key(), None);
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
        .name("wallpaper-sleep".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(watch(&wake)) {
                eprintln!("wallpaper: waking from sleep can't be followed: {error}");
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
