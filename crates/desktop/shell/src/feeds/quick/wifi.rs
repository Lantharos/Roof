use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use futures_lite::{StreamExt, stream};
use serde_json::{Value, json};
use zbus::{Connection, MessageStream, OwnedObjectPath, OwnedVariant};

use feeds::Notifier;
use status::bus::{changes, property};

const MANAGER: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const WIRELESS: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const ACCESS_POINT: &str = "org.freedesktop.NetworkManager.AccessPoint";
const SETTINGS: &str = "org.freedesktop.NetworkManager.Settings";
const SETTINGS_PATH: &str = "/org/freedesktop/NetworkManager/Settings";
const CONNECTION: &str = "org.freedesktop.NetworkManager.Settings.Connection";
const WIFI_DEVICE: u32 = 2;
const ACTIVATING: std::ops::Range<u32> = 40..100;

type Settings = HashMap<String, HashMap<String, OwnedVariant>>;

pub(super) async fn follow(
    connection: Connection,
    notifier: Notifier,
    browsing: Arc<AtomicBool>,
    requests: async_channel::Receiver<(String, String)>,
) -> zbus::Result<()> {
    let signals = MessageStream::for_match_rule(changes(MANAGER)?, &connection, None).await?;
    let mut events = std::pin::pin!(stream::or(signals.map(|_| None), requests.map(Some)));
    let mut pending: Vec<Attempt> = Vec::new();
    loop {
        notifier.publish(
            "wifi",
            snapshot(&connection, browsing.load(Ordering::Relaxed))
                .await
                .to_string(),
        );
        match events.next().await {
            None => return Ok(()),
            Some(Some((path, ssid))) => match join(&connection, &path, &ssid).await {
                Ok(Some(attempt)) => pending.push(attempt),
                Ok(None) => {}
                Err(error) => eprintln!("shell: Wi-Fi activation failed: {error}"),
            },
            Some(None) => {}
        }
        for index in (0..pending.len()).rev() {
            if pending[index].finished(&connection).await {
                pending.swap_remove(index);
            }
        }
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

struct Attempt {
    profile: OwnedObjectPath,
    active: OwnedObjectPath,
}

impl Attempt {
    async fn finished(&self, connection: &Connection) -> bool {
        const ACTIVE: &str = "org.freedesktop.NetworkManager.Connection.Active";
        const CONNECTING: u32 = 1;
        const CONNECTED: u32 = 2;
        match property::<u32>(connection, MANAGER, self.active.as_str(), ACTIVE, "State").await {
            Some(CONNECTING) => return false,
            Some(CONNECTED) => {
                if let Err(error) = connection
                    .call_method(
                        Some(MANAGER),
                        self.profile.as_str(),
                        Some(CONNECTION),
                        "Save",
                        &(),
                    )
                    .await
                {
                    eprintln!("shell: the Wi-Fi profile wasn't saved: {error}");
                }
            }
            _ => {}
        }
        true
    }
}

async fn join(connection: &Connection, point: &str, ssid: &str) -> zbus::Result<Option<Attempt>> {
    let Some(device) = device(connection).await else {
        return Ok(None);
    };
    let point = OwnedObjectPath::try_from(point)?;
    if let Some(saved) = saved(connection, ssid).await {
        connection
            .call_method(
                Some(MANAGER),
                ROOT,
                Some(MANAGER),
                "ActivateConnection",
                &(saved, &device, point),
            )
            .await?;
        return Ok(None);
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
    let (profile, active, _): (_, _, HashMap<String, OwnedVariant>) = reply.body().deserialize()?;
    Ok(Some(Attempt { profile, active }))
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
