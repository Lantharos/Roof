use std::collections::HashMap;

use futures_lite::StreamExt;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath, OwnedVariant};

use feeds::Notifier;

const BLUEZ: &str = "org.bluez";
const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";

type Interfaces = HashMap<String, HashMap<String, OwnedVariant>>;
type Objects = HashMap<OwnedObjectPath, Interfaces>;

pub(super) async fn follow(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BLUEZ)
        .build()?;
    let mut stream = MessageStream::for_match_rule(rule, &connection, None).await?;
    loop {
        notifier.publish("bluez", snapshot(&connection).await.to_string());
        if stream.next().await.is_none() {
            return Ok(());
        }
    }
}

fn text(properties: &HashMap<String, OwnedVariant>, key: &str) -> String {
    properties
        .get(key)
        .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
        .unwrap_or_default()
}

fn flag(properties: &HashMap<String, OwnedVariant>, key: &str) -> bool {
    properties
        .get(key)
        .is_some_and(|value| bool::try_from(value).unwrap_or(false))
}

async fn objects(connection: &Connection) -> Option<Objects> {
    let reply = connection
        .call_method(
            Some(BLUEZ),
            "/",
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        )
        .await
        .ok()?;
    reply.body().deserialize().ok()
}

async fn snapshot(connection: &Connection) -> Value {
    let Some(objects) = objects(connection).await else {
        return json!({ "available": false });
    };
    let Some(adapter) = objects
        .values()
        .find_map(|interfaces| interfaces.get(ADAPTER))
    else {
        return json!({ "available": false });
    };
    let mut devices: Vec<Value> = objects
        .iter()
        .filter_map(|(path, interfaces)| {
            let device = interfaces.get(DEVICE)?;
            (flag(device, "Paired") || flag(device, "Connected")).then(|| {
                json!({
                    "path": path.as_str(),
                    "name": text(device, "Alias"),
                    "icon": text(device, "Icon"),
                    "connected": flag(device, "Connected"),
                })
            })
        })
        .collect();
    devices.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    json!({ "available": true, "powered": flag(adapter, "Powered"), "devices": devices })
}

pub(super) async fn set_powered(connection: &Connection, session: &Connection, powered: bool) {
    if let Ok(radios) = crate::devices::RADIOS.proxy(session).await {
        let _ = radios.set_property("BluetoothAirplaneMode", !powered).await;
    }
    let Some(objects) = objects(connection).await else {
        return;
    };
    for (path, _) in objects
        .iter()
        .filter(|(_, interfaces)| interfaces.contains_key(ADAPTER))
    {
        let _ = connection
            .call_method(
                Some(BLUEZ),
                path.as_str(),
                Some("org.freedesktop.DBus.Properties"),
                "Set",
                &(ADAPTER, "Powered", zbus::Variant::from(powered)),
            )
            .await;
    }
}

pub(super) async fn link(connection: &Connection, device: &str, connect: bool) {
    let method = if connect { "Connect" } else { "Disconnect" };
    let _ = connection
        .call_method(Some(BLUEZ), device, Some(DEVICE), method, &())
        .await;
}
