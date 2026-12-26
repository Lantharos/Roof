use std::sync::{Arc, Mutex};

use serde_json::Value;
use zbus::Connection;

use super::item::{self, Item};
use super::watcher::{WATCHER, WATCHER_PATH};
use crate::lanes::Worker;
use feeds::Notifier;

const MOST_PER_APP: usize = 8;

pub(super) struct Refresher {
    pub(super) connection: Connection,
    pub(super) items: Items,
}

impl Worker for Refresher {
    type Job = (String, String);
    type Lane = (String, String);

    fn lane(job: &Self::Job) -> Self::Lane {
        job.clone()
    }

    fn replaces(_: &Self::Job, _: &Self::Job) -> bool {
        true
    }

    async fn run(&self, (bus, path): Self::Job) {
        self.items.refresh(&self.connection, &bus, &path).await;
    }
}

#[derive(Clone)]
pub(super) struct Items {
    list: Arc<Mutex<Vec<Item>>>,
    notifier: Notifier,
}

impl Items {
    pub(super) fn new(notifier: Notifier) -> Self {
        Self {
            list: Arc::default(),
            notifier,
        }
    }

    pub(super) fn ids(&self) -> Vec<String> {
        self.lock().iter().map(Item::id).collect()
    }

    pub(super) fn knows(&self, bus: &str, path: &str) -> bool {
        self.lock()
            .iter()
            .any(|item| item.bus == bus && item.path == path)
    }

    pub(super) fn full(&self, bus: &str) -> bool {
        self.lock().iter().filter(|item| item.bus == bus).count() >= MOST_PER_APP
    }

    async fn refresh(&self, connection: &Connection, bus: &str, path: &str) {
        let owner = || {
            self.lock()
                .iter()
                .filter(|item| item.bus == bus)
                .find_map(|item| item.owner.clone())
        };
        let Some(fresh) = item::fetch(connection, bus, path, owner).await else {
            return;
        };
        let added = {
            let mut list = self.lock();
            match list
                .iter_mut()
                .find(|item| item.bus == bus && item.path == path)
            {
                Some(known) => {
                    *known = fresh;
                    None
                }
                None => {
                    let id = fresh.id();
                    list.push(fresh);
                    Some(id)
                }
            }
        };
        self.publish();
        if let Some(id) = added {
            announce(connection, "StatusNotifierItemRegistered", &id).await;
        }
    }

    pub(super) async fn forget(&self, connection: &Connection, bus: &str) {
        let removed: Vec<String> = {
            let mut list = self.lock();
            let gone = list
                .iter()
                .filter(|item| item.bus == bus)
                .map(Item::id)
                .collect();
            list.retain(|item| item.bus != bus);
            gone
        };
        if removed.is_empty() {
            return;
        }
        self.publish();
        for id in removed {
            announce(connection, "StatusNotifierItemUnregistered", &id).await;
        }
    }

    pub(super) fn address(&self, id: &str) -> Option<Item> {
        self.lock().iter().find(|item| item.id() == id).cloned()
    }

    fn publish(&self) {
        let shown: Vec<Value> = self
            .lock()
            .iter()
            .filter_map(|item| item.shown.clone())
            .collect();
        self.notifier
            .publish("tray", Value::Array(shown).to_string());
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Item>> {
        self.list.lock().expect("never poisoned")
    }
}

async fn announce(connection: &Connection, signal: &str, id: &str) {
    let _ = connection
        .emit_signal(None::<()>, WATCHER_PATH, WATCHER, signal, &(id,))
        .await;
}
