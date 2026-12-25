use std::collections::HashMap;

use serde_json::{Value, json};
use status::bus::property as fetch;
use status::signals::Signals;
use zbus::message::Type;
use zbus::{Connection, MatchRule, ObjectPath, OwnedObjectPath, OwnedVariant};

use super::super::objects::{Objects, Properties, property};
use super::{
    ACCESS_POINT, ACTIVATING, ACTIVE, DEVICE, NAME, PROFILE, ROOT, WIRELESS, devices, linked,
    listed,
};

const SETTINGS: &str = "org.freedesktop.NetworkManager.Settings";
const SETTINGS_PATH: &str = "/org/freedesktop/NetworkManager/Settings";
const CONNECTING: u32 = 1;
const CONNECTED: u32 = 2;
const WIFI_DEVICE: u32 = 2;
const ENTERPRISE: u32 = 0x200 | 0x2000;

type Settings = HashMap<String, HashMap<String, OwnedVariant>>;

pub(super) fn shown(objects: &Objects, browsing: bool) -> Value {
    let found = devices(objects)
        .find(|(_, device)| property(device, "DeviceType") == Some(WIFI_DEVICE))
        .and_then(|(path, device)| Some((device, objects.get(&path, WIRELESS)?)));
    let Some((device, wireless)) = found else {
        return json!({ "available": false });
    };
    let enabled = objects
        .get(ROOT, NAME)
        .and_then(|manager| property(manager, "WirelessEnabled"));
    let state: u32 = property(device, "State").unwrap_or(0);
    let current = linked(objects, wireless, "ActiveAccessPoint", ACCESS_POINT);
    let networks = if browsing {
        networks(objects, wireless)
    } else {
        Vec::new()
    };
    json!({
        "available": true,
        "enabled": enabled.unwrap_or(false),
        "connecting": ACTIVATING.contains(&state),
        "ssid": current.map(name),
        "strength": current.map(strength),
        "networks": networks,
    })
}

fn name(point: &Properties) -> String {
    let ssid: Option<Vec<u8>> = point
        .get("Ssid")
        .and_then(|ssid| ssid.try_clone().ok()?.try_into().ok());
    String::from_utf8_lossy(&ssid.unwrap_or_default()).into_owned()
}

fn strength(point: &Properties) -> u8 {
    property(point, "Strength").unwrap_or(0)
}

fn networks(objects: &Objects, wireless: &Properties) -> Vec<Value> {
    let active = property::<&ObjectPath>(wireless, "ActiveAccessPoint").map(ObjectPath::as_str);
    let mut preferred: HashMap<String, (bool, u8, String, &Properties)> = HashMap::new();
    for path in listed(Some(wireless), "AccessPoints") {
        let Some(point) = objects.get(&path, ACCESS_POINT) else {
            continue;
        };
        let ssid = name(point);
        if ssid.is_empty() {
            continue;
        }
        let rank = (Some(path.as_str()) == active, strength(point));
        if preferred
            .get(&ssid)
            .is_none_or(|(active, strength, ..)| rank > (*active, *strength))
        {
            preferred.insert(ssid, (rank.0, rank.1, path, point));
        }
    }
    let mut networks: Vec<_> = preferred.into_iter().collect();
    networks.sort_by(|(a, (_, near, ..)), (b, (_, far, ..))| far.cmp(near).then_with(|| a.cmp(b)));
    networks
        .into_iter()
        .map(|(ssid, (active, strength, path, point))| {
            let flags = |name| property::<u32>(point, name).unwrap_or(0);
            json!({
                "ssid": ssid,
                "strength": strength,
                "enterprise": (flags("RsnFlags") | flags("WpaFlags")) & ENTERPRISE != 0,
                "path": path,
                "active": active,
            })
        })
        .collect()
}

async fn device(connection: &Connection) -> Option<OwnedObjectPath> {
    let reply = connection
        .call_method(Some(NAME), ROOT, Some(NAME), "GetDevices", &())
        .await
        .ok()?;
    let devices: Vec<OwnedObjectPath> = reply.body().deserialize().ok()?;
    for path in devices {
        if fetch::<u32>(connection, NAME, path.as_str(), DEVICE, "DeviceType").await
            == Some(WIFI_DEVICE)
        {
            return Some(path);
        }
    }
    None
}

pub(in crate::feeds) async fn set_enabled(connection: &Connection, enabled: bool) {
    let _ = connection
        .call_method(
            Some(NAME),
            ROOT,
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &(NAME, "WirelessEnabled", zbus::Variant::from(enabled)),
        )
        .await;
}

pub(in crate::feeds) async fn scan(connection: &Connection) {
    if let Some(device) = device(connection).await {
        let options: HashMap<&str, zbus::Variant> = HashMap::new();
        let _ = connection
            .call_method(
                Some(NAME),
                device.as_str(),
                Some(WIRELESS),
                "RequestScan",
                &options,
            )
            .await;
    }
}

pub(in crate::feeds) async fn disconnect(connection: &Connection) {
    if let Some(device) = device(connection).await {
        let _ = connection
            .call_method(Some(NAME), device.as_str(), Some(DEVICE), "Disconnect", &())
            .await;
    }
}

pub(in crate::feeds) async fn join(
    connection: &Connection,
    point: &str,
    ssid: &str,
) -> zbus::Result<()> {
    let Some(device) = device(connection).await else {
        return Ok(());
    };
    let point = OwnedObjectPath::try_from(point)?;
    if let Some(saved) = saved(connection, ssid).await {
        return connection
            .call_method(
                Some(NAME),
                ROOT,
                Some(NAME),
                "ActivateConnection",
                &(saved, &device, point),
            )
            .await
            .map(drop);
    }
    let blank: Settings = HashMap::new();
    let options = HashMap::from([("persist", zbus::Variant::from("volatile"))]);
    let reply = connection
        .call_method(
            Some(NAME),
            ROOT,
            Some(NAME),
            "AddAndActivateConnection2",
            &(blank, &device, point, options),
        )
        .await?;
    let (profile, active, _): (
        OwnedObjectPath,
        OwnedObjectPath,
        HashMap<String, OwnedVariant>,
    ) = reply.body().deserialize()?;
    if connects(connection, &active).await? {
        connection
            .call_method(Some(NAME), profile.as_str(), Some(PROFILE), "Save", &())
            .await?;
    }
    Ok(())
}

async fn connects(connection: &Connection, active: &OwnedObjectPath) -> zbus::Result<bool> {
    let progress = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .path(active)
        .build()?;
    let mut signals = Signals::follow(connection, [progress]).await?;
    loop {
        let state = fetch::<u32>(connection, NAME, active.as_str(), ACTIVE, "State");
        match signals.during(state).await {
            Some(CONNECTING) => signals.changed().await?,
            state => return Ok(state == Some(CONNECTED)),
        };
    }
}

async fn saved(connection: &Connection, ssid: &str) -> Option<OwnedObjectPath> {
    let reply = connection
        .call_method(
            Some(NAME),
            SETTINGS_PATH,
            Some(SETTINGS),
            "ListConnections",
            &(),
        )
        .await
        .ok()?;
    let paths: Vec<OwnedObjectPath> = reply.body().deserialize().ok()?;
    for path in paths {
        let Ok(reply) = connection
            .call_method(Some(NAME), path.as_str(), Some(PROFILE), "GetSettings", &())
            .await
        else {
            continue;
        };
        let Ok(settings) = reply.body().deserialize::<Settings>() else {
            continue;
        };
        let named = settings
            .get("802-11-wireless")
            .and_then(|wireless| wireless.get("ssid"))
            .and_then(|value| Vec::<u8>::try_from(value.try_clone().ok()?).ok());
        if named.as_deref() == Some(ssid.as_bytes()) {
            return Some(path);
        }
    }
    None
}
