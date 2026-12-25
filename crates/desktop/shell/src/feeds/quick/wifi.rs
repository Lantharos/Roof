use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, OwnedObjectPath, OwnedVariant};

use feeds::Notifier;
use status::bus::{changes, property};
use status::signals::Signals;

const MANAGER: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const WIRELESS: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const ACCESS_POINT: &str = "org.freedesktop.NetworkManager.AccessPoint";
const SETTINGS: &str = "org.freedesktop.NetworkManager.Settings";
const SETTINGS_PATH: &str = "/org/freedesktop/NetworkManager/Settings";
const CONNECTION: &str = "org.freedesktop.NetworkManager.Settings.Connection";
const ACTIVE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const CONNECTING: u32 = 1;
const CONNECTED: u32 = 2;
const WIFI_DEVICE: u32 = 2;
const ACTIVATING: std::ops::Range<u32> = 40..100;

type Settings = HashMap<String, HashMap<String, OwnedVariant>>;

pub(super) async fn follow(
    connection: Connection,
    notifier: Notifier,
    browsing: Arc<AtomicBool>,
) -> zbus::Result<()> {
    let mut signals = Signals::follow(&connection, [changes(MANAGER)?]).await?;
    loop {
        let state = signals
            .during(snapshot(&connection, browsing.load(Ordering::Relaxed)))
            .await;
        notifier.publish("wifi", state.to_string());
        signals.changed().await?;
    }
}

pub(super) async fn device(connection: &Connection) -> Option<OwnedObjectPath> {
    let reply = connection
        .call_method(Some(MANAGER), ROOT, Some(MANAGER), "GetDevices", &())
        .await
        .ok()?;
    let devices: Vec<OwnedObjectPath> = reply.body().deserialize().ok()?;
    for path in devices {
        if property::<u32>(connection, MANAGER, path.as_str(), DEVICE, "DeviceType").await
            == Some(WIFI_DEVICE)
        {
            return Some(path);
        }
    }
    None
}

pub(super) async fn snapshot(connection: &Connection, browsing: bool) -> Value {
    let Some(device) = device(connection).await else {
        return json!({ "available": false });
    };
    let path = device.as_str();
    let enabled = property::<bool>(connection, MANAGER, ROOT, MANAGER, "WirelessEnabled")
        .await
        .unwrap_or(false);
    let state = property::<u32>(connection, MANAGER, path, DEVICE, "State")
        .await
        .unwrap_or(0);
    let active =
        property::<OwnedObjectPath>(connection, MANAGER, path, WIRELESS, "ActiveAccessPoint").await;
    let current = match &active {
        Some(point) if point.as_str() != "/" => access_point(connection, point.as_str()).await,
        _ => None,
    };
    let networks = if browsing {
        networks(connection, path, active.as_ref()).await
    } else {
        Vec::new()
    };
    json!({
        "available": true,
        "enabled": enabled,
        "connecting": ACTIVATING.contains(&state),
        "ssid": current.as_ref().map(|point| point["ssid"].clone()),
        "strength": current.as_ref().map(|point| point["strength"].clone()),
        "networks": networks,
    })
}

async fn access_point(connection: &Connection, path: &str) -> Option<Value> {
    let ssid: Vec<u8> = property(connection, MANAGER, path, ACCESS_POINT, "Ssid").await?;
    let strength = property::<u8>(connection, MANAGER, path, ACCESS_POINT, "Strength")
        .await
        .unwrap_or(0);
    let security = property::<u32>(connection, MANAGER, path, ACCESS_POINT, "RsnFlags")
        .await
        .unwrap_or(0)
        | property::<u32>(connection, MANAGER, path, ACCESS_POINT, "WpaFlags")
            .await
            .unwrap_or(0);
    const ENTERPRISE: u32 = 0x200 | 0x2000;
    Some(
        json!({ "ssid": String::from_utf8_lossy(&ssid), "strength": strength, "enterprise": security & ENTERPRISE != 0, "path": path }),
    )
}

async fn networks(
    connection: &Connection,
    device: &str,
    active: Option<&OwnedObjectPath>,
) -> Vec<Value> {
    let points: Vec<OwnedObjectPath> =
        property(connection, MANAGER, device, WIRELESS, "AccessPoints")
            .await
            .unwrap_or_default();
    let rank = |point: &Value| (point["active"] == true, point["strength"].as_u64());
    let mut preferred: HashMap<String, Value> = HashMap::new();
    for point in &points {
        let Some(mut found) = access_point(connection, point.as_str()).await else {
            continue;
        };
        let ssid = found["ssid"].as_str().unwrap_or_default().to_owned();
        if ssid.is_empty() {
            continue;
        }
        found["active"] = json!(Some(point) == active);
        if preferred
            .get(&ssid)
            .is_none_or(|known| rank(&found) > rank(known))
        {
            preferred.insert(ssid, found);
        }
    }
    let mut listed: Vec<Value> = preferred.into_values().collect();
    listed.sort_by_key(|point| std::cmp::Reverse(point["strength"].as_u64()));
    listed
}

pub(super) async fn set_enabled(connection: &Connection, enabled: bool) {
    let _ = connection
        .call_method(
            Some(MANAGER),
            ROOT,
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &(MANAGER, "WirelessEnabled", zbus::Variant::from(enabled)),
        )
        .await;
}

pub(super) async fn scan(connection: &Connection) {
    if let Some(device) = device(connection).await {
        let options: HashMap<&str, zbus::Variant> = HashMap::new();
        let _ = connection
            .call_method(
                Some(MANAGER),
                device.as_str(),
                Some(WIRELESS),
                "RequestScan",
                &options,
            )
            .await;
    }
}

pub(super) async fn disconnect(connection: &Connection) {
    if let Some(device) = device(connection).await {
        let _ = connection
            .call_method(
                Some(MANAGER),
                device.as_str(),
                Some(DEVICE),
                "Disconnect",
                &(),
            )
            .await;
    }
}

pub(super) async fn join(connection: &Connection, point: &str, ssid: &str) -> zbus::Result<()> {
    let Some(device) = device(connection).await else {
        return Ok(());
    };
    let point = OwnedObjectPath::try_from(point)?;
    if let Some(saved) = saved(connection, ssid).await {
        return connection
            .call_method(
                Some(MANAGER),
                ROOT,
                Some(MANAGER),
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
            Some(MANAGER),
            ROOT,
            Some(MANAGER),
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
            .call_method(
                Some(MANAGER),
                profile.as_str(),
                Some(CONNECTION),
                "Save",
                &(),
            )
            .await?;
    }
    Ok(())
}

async fn connects(connection: &Connection, active: &OwnedObjectPath) -> zbus::Result<bool> {
    let progress = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(MANAGER)
        .path(active)
        .build()?;
    let mut signals = Signals::follow(connection, [progress]).await?;
    loop {
        let state = property::<u32>(connection, MANAGER, active.as_str(), ACTIVE, "State");
        match signals.during(state).await {
            Some(CONNECTING) => signals.changed().await?,
            state => return Ok(state == Some(CONNECTED)),
        };
    }
}

async fn saved(connection: &Connection, ssid: &str) -> Option<OwnedObjectPath> {
    let reply = connection
        .call_method(
            Some(MANAGER),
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
            .call_method(
                Some(MANAGER),
                path.as_str(),
                Some(CONNECTION),
                "GetSettings",
                &(),
            )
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
