use futures_lite::StreamExt;
use serde_json::json;
use zbus::Connection;

use super::super::bus::{changes, property};
use super::Notifier;

const UPOWER: &str = "org.freedesktop.UPower";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE: &str = "org.freedesktop.UPower.Device";
const CHARGING: u32 = 1;
const FULL: u32 = 4;

pub(crate) async fn watch(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let mut stream = changes(&connection, UPOWER).await?;
    loop {
        notifier.publish("battery", snapshot(&connection).await);
        while let Some(message) = stream.next().await {
            if message?
                .header()
                .path()
                .is_some_and(|path| path.as_str() == DISPLAY)
            {
                break;
            }
        }
    }
}

async fn snapshot(connection: &Connection) -> String {
    let present = property::<bool>(connection, UPOWER, DISPLAY, DEVICE, "IsPresent")
        .await
        .unwrap_or(false);
    let percent = property::<f64>(connection, UPOWER, DISPLAY, DEVICE, "Percentage")
        .await
        .unwrap_or(0.0);
    let state = property::<u32>(connection, UPOWER, DISPLAY, DEVICE, "State")
        .await
        .unwrap_or(0);
    json!({
        "present": present,
        "percent": percent.round(),
        "charging": state == CHARGING || state == FULL,
    })
    .to_string()
}
