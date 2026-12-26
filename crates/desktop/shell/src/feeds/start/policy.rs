use async_channel::Sender;
use async_io::Async;
use feeds::outbox::Outbox;
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use serde_json::{Value, json};
use std::fs;

const DIRECTORY: &str = "/run/luft/policy";

fn policy() -> Value {
    let rules = fs::read(format!("{DIRECTORY}/policy.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .unwrap_or_default();
    let user = glib::user_name();
    let user = user.to_string_lossy();
    let kiosk = &rules["kiosk"];
    let single = &rules["one-app"];
    let apps = if kiosk["account"] == user.as_ref()
        && (kiosk["app"].is_string() || kiosk["site"].is_string())
    {
        Some(kiosk["app"].as_str().into_iter().collect::<Vec<_>>())
    } else if single["accounts"]
        .as_array()
        .is_some_and(|list| list.iter().any(|person| person == user.as_ref()))
    {
        let mut allowed = vec!["com.lantharos.settings"];
        allowed.extend(
            single["apps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str),
        );
        Some(allowed)
    } else {
        None
    };
    json!({ "apps": apps, "hidden": rules["settings"]["hidden"], "home": glib::home_dir() })
}

pub(super) async fn watch(updates: &Outbox, queries: &Sender<String>) {
    let watcher = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)
        .ok()
        .filter(|fd| {
            inotify::add_watch(
                fd,
                DIRECTORY,
                WatchFlags::MOVED_TO
                    | WatchFlags::CLOSE_WRITE
                    | WatchFlags::DELETE
                    | WatchFlags::MOVED_FROM,
            )
            .is_ok()
        })
        .and_then(|fd| Async::new(fd).ok());
    let mut sent = Value::Null;
    loop {
        let next = policy();
        if next != sent {
            if next["apps"].is_array() {
                let _ = queries.force_send(String::new());
            }
            updates.send("search-access", next.to_string());
            sent = next;
        }
        let Some(watcher) = &watcher else {
            return std::future::pending().await;
        };
        let mut bytes = [0u8; 4096];
        if watcher
            .read_with(|fd| rustix::io::read(fd, &mut bytes).map_err(Into::into))
            .await
            .is_err()
        {
            return std::future::pending().await;
        }
    }
}
