use std::collections::HashMap;
use std::fs;

use serde_json::{Value, json};
use status::bus::property as fetch;
use zbus::{Connection, OwnedObjectPath, OwnedVariant};

use super::super::objects::{Objects, Properties, property};
use super::{ACTIVATING, DEVICE, ETHERNET, NAME, ROOT, TETHER, devices};

const ETHERNET_DEVICE: u32 = 1;
const BLUETOOTH_DEVICE: u32 = 5;
const MODEM_DEVICE: u32 = 8;
const CONNECTED: u32 = 100;

pub(super) fn shown(objects: &Objects) -> Value {
    devices(objects)
        .filter_map(|(path, device)| link(objects, &path, device))
        .collect()
}

fn link(objects: &Objects, path: &str, device: &Properties) -> Option<Value> {
    let kind = match property(device, "DeviceType")? {
        ETHERNET_DEVICE => {
            let ethernet = objects.get(path, ETHERNET)?;
            if property(ethernet, "Carrier") != Some(true) {
                return None;
            }
            match property(device, "Driver") {
                Some("ipheth" | "rndis_host") => "phone",
                _ => "wired",
            }
        }
        MODEM_DEVICE => "mobile",
        BLUETOOTH_DEVICE => "tether",
        _ => return None,
    };
    let interface: &str = property(device, "Interface").unwrap_or_default();
    let label = match kind {
        "phone" => product(interface),
        "tether" => objects
            .get(path, TETHER)
            .and_then(|tether| property::<&str>(tether, "Name"))
            .map(str::to_owned),
        _ => None,
    };
    let state: u32 = property(device, "State").unwrap_or_default();
    let connecting = ACTIVATING.contains(&state);
    Some(json!({
        "path": path,
        "kind": kind,
        "name": label.unwrap_or_else(|| interface.to_owned()),
        "active": state == CONNECTED || connecting,
        "connecting": connecting,
    }))
}

fn product(interface: &str) -> Option<String> {
    if interface.is_empty() || interface.contains('/') {
        return None;
    }
    let product = fs::read_to_string(format!("/sys/class/net/{interface}/device/../product"));
    Some(product.ok()?.trim().replace('_', " "))
}

pub(in crate::feeds) async fn set_connected(
    connection: &Connection,
    path: &str,
    on: bool,
) -> zbus::Result<()> {
    if !on {
        connection
            .call_method(Some(NAME), path, Some(DEVICE), "Disconnect", &())
            .await?;
        return Ok(());
    }
    let profiles: Vec<OwnedObjectPath> =
        fetch(connection, NAME, path, DEVICE, "AvailableConnections")
            .await
            .unwrap_or_default();
    let device = OwnedObjectPath::try_from(path)?;
    let automatic = OwnedObjectPath::try_from("/")?;
    if profiles.is_empty() {
        let defaults: HashMap<&str, HashMap<&str, OwnedVariant>> = HashMap::new();
        connection
            .call_method(
                Some(NAME),
                ROOT,
                Some(NAME),
                "AddAndActivateConnection",
                &(defaults, device, automatic),
            )
            .await?;
    } else {
        connection
            .call_method(
                Some(NAME),
                ROOT,
                Some(NAME),
                "ActivateConnection",
                &(&automatic, device, &automatic),
            )
            .await?;
    }
    Ok(())
}
