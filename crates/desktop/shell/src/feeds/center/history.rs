use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::sync::Arc;
use zbus::wire::{
    self, LE,
    serialized::{Context, Data},
};

use super::{
    daemon::Notifications,
    gtk::{self, Fields, Notice},
};

type Record = (u64, bool, String, String, Fields);
pub(super) type Saved = Vec<(u64, bool, Arc<Notice>)>;

fn path() -> std::path::PathBuf {
    gio::glib::user_state_dir().join("roof/notifications")
}

pub(super) fn restore(notifications: &Notifications) {
    let Ok(bytes) = fs::read(path()) else { return };
    let data = Data::new(bytes, Context::new(LE, 0));
    let Ok((records, _)) = data.deserialize::<Vec<Record>>() else {
        return;
    };
    let mut store = notifications.store.lock().expect("never poisoned");
    for (time, seen, app, key, fields) in records {
        if let Ok(entry) = gtk::entry(app, key, fields)
            && entry.policy.enabled
            && entry.policy.keep
        {
            store.restore(entry, time, seen);
        }
    }
    notifications
        .notifier
        .publish("notifications", store.json());
}

pub(super) async fn save(notifications: &Notifications) {
    let saved = notifications
        .store
        .lock()
        .expect("never poisoned")
        .history();
    if let Some(saved) = saved
        && let Err(error) = blocking::unblock(move || write(saved)).await
    {
        eprintln!("roof: could not save notifications: {error}");
    }
}

fn write(saved: Saved) -> std::io::Result<()> {
    let records: Vec<_> = saved
        .iter()
        .map(|(time, seen, notice)| (*time, *seen, &notice.app, &notice.key, &notice.fields))
        .collect();
    let data = wire::to_bytes(Context::new(LE, 0), &records).map_err(std::io::Error::other)?;
    let path = path();
    fs::create_dir_all(path.parent().unwrap())?;
    let next = path.with_extension("new");
    let mut file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(&next)?;
    file.write_all(data.bytes())?;
    fs::rename(next, path)
}
