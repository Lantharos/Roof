use feeds::Notifier;
use serde_json::{Value, json};
use zbus::{Connection, Variant};

use super::objects::{Objects, Service, property};

const BLUEZ: Service = Service {
    name: "org.bluez",
    root: "/",
    used: &[
        (ADAPTER, &["Powered"]),
        (DEVICE, &["Alias", "Icon", "Paired", "Connected"]),
    ],
};
const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";

pub(super) async fn follow(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let mut objects = Objects::follow(connection, &BLUEZ, None).await?;
    loop {
        let connected = objects
            .having(DEVICE)
            .any(|(_, device)| property(device, "Connected") == Some(true));
        notifier.publish("bluetooth", connected.to_string());
        notifier.publish("bluez", shown(&objects).to_string());
        objects.changed().await?;
    }
}

fn shown(objects: &Objects) -> Value {
    let Some((_, adapter)) = objects.having(ADAPTER).next() else {
        return json!({ "available": false });
    };
    let mut devices: Vec<Value> = objects
        .having(DEVICE)
        .filter_map(|(path, device)| {
            let flag = |name| property(device, name).unwrap_or(false);
            let text = |name| property::<&str>(device, name).unwrap_or_default();
            (flag("Paired") || flag("Connected")).then(|| {
                json!({
                    "path": path,
                    "name": text("Alias"),
                    "icon": text("Icon"),
                    "connected": flag("Connected"),
                })
            })
        })
        .collect();
    devices.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let powered = property(adapter, "Powered").unwrap_or(false);
    json!({ "available": true, "powered": powered, "devices": devices })
}

pub(in crate::feeds) async fn set_powered(
    connection: &Connection,
    session: &Connection,
    powered: bool,
) {
    if let Ok(radios) = crate::devices::RADIOS.proxy(session).await {
        let _ = radios.set_property("BluetoothAirplaneMode", !powered).await;
    }
    for (adapter, _) in BLUEZ
        .list(connection)
        .await
        .iter()
        .filter(|(_, interfaces)| interfaces.contains_key(ADAPTER))
    {
        let _ = connection
            .call_method(
                Some(BLUEZ.name),
                adapter.as_str(),
                Some("org.freedesktop.DBus.Properties"),
                "Set",
                &(ADAPTER, "Powered", Variant::from(powered)),
            )
            .await;
    }
}

/// Connects or disconnects a device, which answers when it's done, however long that takes.
pub(in crate::feeds) async fn link(device: &str, connect: bool) -> zbus::Result<()> {
    let method = if connect { "Connect" } else { "Disconnect" };
    Connection::system()
        .await?
        .call_method(Some(BLUEZ.name), device, Some(DEVICE), method, &())
        .await
        .map(drop)
}
