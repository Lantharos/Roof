mod bluetooth;
mod network;
mod objects;

use feeds::Notifier;
use feeds::bus;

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
