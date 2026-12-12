use std::sync::{Arc, Mutex};

use serde_json::Value;
use zbus::Connection;

use super::item::{self, Item};
use crate::feeds::notifier::Notifier;

const MOST_PER_APP: usize = 8;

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

    pub(super) async fn refresh(&self, connection: &Connection, bus: &str, path: &str) {
        let Some(fresh) = item::fetch(connection, bus, path).await else {
            return;
        };
        {
            let mut list = self.lock();
            match list
                .iter_mut()
                .find(|item| item.bus == bus && item.path == path)
            {
                Some(known) => *known = fresh,
                None => list.push(fresh),
            }
        }
        self.publish();
    }

    pub(super) fn forget(&self, bus: &str) {
        let removed = {
            let mut list = self.lock();
            let before = list.len();
            list.retain(|item| item.bus != bus);
            before != list.len()
        };
        if removed {
            self.publish();
        }
    }

    pub(super) fn address(&self, id: &str) -> Option<(String, String, Option<String>)> {
        self.lock()
            .iter()
            .find(|item| item.id() == id)
            .map(|item| (item.bus.clone(), item.path.clone(), item.menu.clone()))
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
