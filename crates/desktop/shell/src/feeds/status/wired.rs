use std::collections::HashMap;

use serde_json::{Value, json};
use status::bus::property;
use zbus::{Connection, OwnedObjectPath, OwnedVariant};

const MANAGER: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const ETHERNET: &str = "org.freedesktop.NetworkManager.Device.Wired";
const ETHERNET_DEVICE: u32 = 1;
const BLUETOOTH_DEVICE: u32 = 5;
const MODEM_DEVICE: u32 = 8;
const ACTIVATING: std::ops::Range<u32> = 40..100;
const CONNECTED: u32 = 100;

pub(crate) async fn snapshot(connection: &Connection) -> Value {
    let paths: Vec<OwnedObjectPath> = property(connection, MANAGER, ROOT, MANAGER, "Devices")
        .await
        .unwrap_or_default();
    let mut devices = Vec::new();
    for path in &paths {
        let path = path.as_str();
        let kind = match property::<u32>(connection, MANAGER, path, DEVICE, "DeviceType").await {
            Some(ETHERNET_DEVICE) => {
                if property::<bool>(connection, MANAGER, path, ETHERNET, "Carrier").await
                    != Some(true)
                {
                    continue;
                }
                match property::<String>(connection, MANAGER, path, DEVICE, "Driver")
                    .await
                    .as_deref()
                {
                    Some("ipheth" | "rndis_host") => "phone",
                    _ => "wired",
                }
            }
            Some(MODEM_DEVICE) => "mobile",
            Some(BLUETOOTH_DEVICE) => "tether",
            _ => continue,
        };
        let state = property::<u32>(connection, MANAGER, path, DEVICE, "State")
            .await
            .unwrap_or_default();
        let mut name = property::<String>(connection, MANAGER, path, DEVICE, "Interface")
            .await
            .unwrap_or_default();
        if kind == "phone"
            && !name.is_empty()
            && !name.contains('/')
            && let Ok(product) =
                std::fs::read_to_string(format!("/sys/class/net/{name}/device/../product"))
        {
            name = product.trim().replace('_', " ");
        }
        if kind == "tether"
            && let Some(label) = property::<String>(
                connection,
                MANAGER,
                path,
                "org.freedesktop.NetworkManager.Device.Bluetooth",
                "Name",
            )
            .await
        {
            name = label;
        }
        let connecting = ACTIVATING.contains(&state);
        devices.push(json!({
            "path": path,
            "kind": kind,
            "name": name,
            "active": state == CONNECTED || connecting,
            "connecting": connecting
        }));
    }
    Value::Array(devices)
}

pub(crate) async fn set_connected(
    connection: &Connection,
    path: &str,
    on: bool,
) -> zbus::Result<()> {
    if !on {
        connection
            .call_method(Some(MANAGER), path, Some(DEVICE), "Disconnect", &())
            .await?;
        return Ok(());
    }
    let profiles: Vec<OwnedObjectPath> =
        property(connection, MANAGER, path, DEVICE, "AvailableConnections")
            .await
            .unwrap_or_default();
    let device = OwnedObjectPath::try_from(path)?;
    let automatic = OwnedObjectPath::try_from("/")?;
    if profiles.is_empty() {
        let defaults: HashMap<&str, HashMap<&str, OwnedVariant>> = HashMap::new();
        connection
            .call_method(
                Some(MANAGER),
                ROOT,
                Some(MANAGER),
                "AddAndActivateConnection",
                &(defaults, device, automatic),
            )
            .await?;
    } else {
        connection
            .call_method(
                Some(MANAGER),
                ROOT,
                Some(MANAGER),
                "ActivateConnection",
                &(&automatic, device, &automatic),
            )
            .await?;
    }
    Ok(())
}
