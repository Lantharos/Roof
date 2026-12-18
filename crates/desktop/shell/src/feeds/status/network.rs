use futures_lite::StreamExt;
use serde_json::json;
use zbus::Connection;
use zbus::OwnedObjectPath;

use super::Notifier;
use status::bus::{changes, property};

const MANAGER: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const ACTIVE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const ACCESS_POINT: &str = "org.freedesktop.NetworkManager.AccessPoint";
const ACCESS_POINTS: &str = "/org/freedesktop/NetworkManager/AccessPoint/";
const CONNECTING: u32 = 40;
const WIRELESS: &str = "802-11-wireless";
const WIRED: &str = "802-3-ethernet";

pub(crate) async fn watch(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let mut stream = changes(&connection, MANAGER).await?;
    let mut wired_changed = true;
    loop {
        if wired_changed {
            notifier.publish(
                "wired",
                super::wired::snapshot(&connection).await.to_string(),
            );
        }
        let (json, access_point) = snapshot(&connection).await;
        notifier.publish("network", json);
        while let Some(message) = stream.next().await {
            let message = message?;
            let header = message.header();
            let Some(path) = header.path().map(|path| path.as_str()) else {
                continue;
            };
            let other_access_point =
                path.starts_with(ACCESS_POINTS) && Some(path) != access_point.as_deref();
            if !other_access_point {
                wired_changed =
                    path == ROOT || path.starts_with("/org/freedesktop/NetworkManager/Devices/");
                break;
            }
        }
    }
}

async fn snapshot(connection: &Connection) -> (String, Option<String>) {
    let state = property::<u32>(connection, MANAGER, ROOT, MANAGER, "State")
        .await
        .unwrap_or(0);
    let kind = property::<String>(connection, MANAGER, ROOT, MANAGER, "PrimaryConnectionType")
        .await
        .unwrap_or_default();
    match kind.as_str() {
        WIRELESS => {
            let access_point = access_point(connection).await;
            let strength = match &access_point {
                Some(path) => {
                    property::<u8>(connection, MANAGER, path, ACCESS_POINT, "Strength").await
                }
                None => None,
            };
            let json = json!({ "kind": "wireless", "strength": strength.unwrap_or(0) });
            (json.to_string(), access_point)
        }
        "gsm" | "cdma" | "bluetooth" => (json!({"kind":"mobile"}).to_string(), None),
        WIRED => (json!({ "kind": "wired" }).to_string(), None),
        _ if state == CONNECTING => (json!({ "kind": "connecting" }).to_string(), None),
        _ => (json!({ "kind": "offline" }).to_string(), None),
    }
}

async fn access_point(connection: &Connection) -> Option<String> {
    let primary: OwnedObjectPath =
        property(connection, MANAGER, ROOT, MANAGER, "PrimaryConnection").await?;
    let specific: OwnedObjectPath = property(
        connection,
        MANAGER,
        primary.as_str(),
        ACTIVE,
        "SpecificObject",
    )
    .await?;
    Some(specific.as_str().to_owned())
}
