pub(in crate::feeds) mod vpn;
pub(in crate::feeds) mod wifi;
pub(in crate::feeds) mod wired;

use async_channel::Receiver;
use feeds::Notifier;
use futures_lite::future;
use serde_json::{Value, json};
use zbus::{Connection, ObjectPath};

use super::Topics;
use super::objects::{Objects, Properties, Service, property};
use vpn::Profiles;

const NAME: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const WIRELESS: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const ETHERNET: &str = "org.freedesktop.NetworkManager.Device.Wired";
const TETHER: &str = "org.freedesktop.NetworkManager.Device.Bluetooth";
const ACCESS_POINT: &str = "org.freedesktop.NetworkManager.AccessPoint";
const ACTIVE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const PROFILE: &str = "org.freedesktop.NetworkManager.Settings.Connection";
const ACTIVATING: std::ops::Range<u32> = 40..100;
const CONNECTING: u32 = 40;

static MANAGER: Service = Service {
    name: NAME,
    root: "/org/freedesktop",
    used: &[
        (
            NAME,
            &[
                "State",
                "Devices",
                "ActiveConnections",
                "PrimaryConnection",
                "PrimaryConnectionType",
                "WirelessEnabled",
            ],
        ),
        (DEVICE, &["DeviceType", "Driver", "Interface", "State"]),
        (WIRELESS, &["AccessPoints", "ActiveAccessPoint"]),
        (ETHERNET, &["Carrier"]),
        (TETHER, &["Name"]),
        (ACCESS_POINT, &["RsnFlags", "Ssid", "Strength", "WpaFlags"]),
        (ACTIVE, &["Connection", "SpecificObject", "State"]),
        (PROFILE, &[]),
    ],
};

pub(super) async fn follow(
    connection: Connection,
    notifier: Notifier,
    browsed: Receiver<bool>,
) -> zbus::Result<()> {
    let mut objects =
        Objects::follow(connection.clone(), &MANAGER, Some((PROFILE, "Updated"))).await?;
    let mut topics = Topics::new(notifier);
    let mut profiles = Profiles::default();
    let mut browsing = false;
    loop {
        profiles.refresh(&connection, &mut objects).await;
        topics.publish("network", &status(&objects));
        topics.publish("wired", &wired::shown(&objects));
        topics.publish("wifi", &wifi::shown(&objects, browsing));
        topics.publish("vpn", &profiles.shown(&objects));
        let browse = async {
            match browsed.recv().await {
                Ok(on) => Ok(Err(on)),
                Err(_) => future::pending().await,
            }
        };
        let changed = async { objects.changed().await.map(Ok) };
        match future::or(browse, changed).await? {
            Ok(updated) => profiles.forget(&updated),
            Err(on) => browsing = on,
        }
    }
}

fn status(objects: &Objects) -> Value {
    let Some(manager) = objects.get(ROOT, NAME) else {
        return json!({ "kind": "offline" });
    };
    match property(manager, "PrimaryConnectionType").unwrap_or_default() {
        "802-11-wireless" => {
            let strength = linked(objects, manager, "PrimaryConnection", ACTIVE)
                .and_then(|active| linked(objects, active, "SpecificObject", ACCESS_POINT))
                .and_then(|point| property::<u8>(point, "Strength"));
            json!({ "kind": "wireless", "strength": strength.unwrap_or(0) })
        }
        "gsm" | "cdma" | "bluetooth" => json!({ "kind": "mobile" }),
        "802-3-ethernet" => json!({ "kind": "wired" }),
        _ if property(manager, "State") == Some(CONNECTING) => json!({ "kind": "connecting" }),
        _ => json!({ "kind": "offline" }),
    }
}

fn linked<'a>(
    objects: &'a Objects,
    from: &Properties,
    name: &str,
    interface: &str,
) -> Option<&'a Properties> {
    let path: &ObjectPath = property(from, name)?;
    objects.get(path.as_str(), interface)
}

fn listed(from: Option<&Properties>, name: &str) -> Vec<String> {
    from.and_then(|from| from.get(name)?.try_clone().ok())
        .and_then(|paths| Vec::<ObjectPath>::try_from(paths).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|path| path.to_string())
        .collect()
}

/// The network devices, in NetworkManager's order.
fn devices(objects: &Objects) -> impl Iterator<Item = (String, &Properties)> {
    listed(objects.get(ROOT, NAME), "Devices")
        .into_iter()
        .filter_map(|path| {
            let device = objects.get(&path, DEVICE)?;
            Some((path, device))
        })
}
