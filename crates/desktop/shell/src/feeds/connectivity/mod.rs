mod bluetooth;
mod network;
mod objects;

use std::collections::HashMap;

use feeds::Notifier;
use feeds::bus;
use serde_json::Value;

pub(super) use bluetooth::{link, set_powered};
pub(super) use network::{vpn, wifi, wired};

/// Follows Bluetooth and the network. Sending whether Wi-Fi networks are being chosen from lists
/// them, or stops that.
pub(super) fn watch(notifier: &Notifier) -> async_channel::Sender<bool> {
    let (browse, browsed) = async_channel::unbounded();
    bus::watch("bluetooth", notifier.clone(), bluetooth::follow);
    bus::watch("network", notifier.clone(), |connection, notifier| {
        network::follow(connection, notifier, browsed)
    });
    browse
}

/// Publishes what's different from the last time.
struct Topics {
    notifier: Notifier,
    published: HashMap<&'static str, String>,
}

impl Topics {
    fn new(notifier: Notifier) -> Self {
        Self {
            notifier,
            published: HashMap::new(),
        }
    }

    fn publish(&mut self, topic: &'static str, value: &Value) {
        let json = value.to_string();
        if self.published.get(topic) != Some(&json) {
            self.published.insert(topic, json.clone());
            self.notifier.publish(topic, json);
        }
    }
}
