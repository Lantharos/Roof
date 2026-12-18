use std::collections::HashMap;

use feeds::Notifier;
use futures_lite::StreamExt;
use serde_json::json;
use status::bus::property;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath, OwnedVariant, message::Type};

const MANAGER: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";
const SETTINGS: &str = "org.freedesktop.NetworkManager.Settings";
const SETTINGS_PATH: &str = "/org/freedesktop/NetworkManager/Settings";
const PROFILE: &str = "org.freedesktop.NetworkManager.Settings.Connection";
const ACTIVE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const ACTIVE_BASE: &str = "/org/freedesktop/NetworkManager/ActiveConnection/";
type Settings = HashMap<String, HashMap<String, OwnedVariant>>;

async fn load(bus: &Connection) -> Vec<(OwnedObjectPath, String)> {
    let Ok(reply) = bus
        .call_method(
            Some(MANAGER),
            SETTINGS_PATH,
            Some(SETTINGS),
            "ListConnections",
            &(),
        )
        .await
    else {
        return Vec::new();
    };
    let mut profiles = Vec::new();
    for path in reply
        .body()
        .deserialize::<Vec<OwnedObjectPath>>()
        .unwrap_or_default()
    {
        let Ok(reply) = bus
            .call_method(
                Some(MANAGER),
                path.as_str(),
                Some(PROFILE),
                "GetSettings",
                &(),
            )
            .await
        else {
            continue;
        };
        let Ok(mut settings) = reply.body().deserialize::<Settings>() else {
            continue;
        };
        let Some(entry) = settings.get_mut("connection") else {
            continue;
        };
        let mut read = |name: &str| {
            entry
                .remove(name)
                .and_then(|value| String::try_from(value).ok())
        };
        if matches!(read("type").as_deref(), Some("vpn" | "wireguard"))
            && let Some(id) = read("id")
        {
            profiles.push((path, id));
        }
    }
    profiles.sort_by(|a, b| a.1.cmp(&b.1));
    profiles
}

async fn snapshot(bus: &Connection, profiles: &[(OwnedObjectPath, String)]) -> String {
    let mut active = HashMap::new();
    if !profiles.is_empty() {
        let paths: Vec<OwnedObjectPath> =
            property(bus, MANAGER, ROOT, MANAGER, "ActiveConnections")
                .await
                .unwrap_or_default();
        for path in paths {
            let Some(profile) =
                property::<OwnedObjectPath>(bus, MANAGER, path.as_str(), ACTIVE, "Connection")
                    .await
            else {
                continue;
            };
            if !profiles.iter().any(|(id, _)| *id == profile) {
                continue;
            }
            let state = property::<u32>(bus, MANAGER, path.as_str(), ACTIVE, "State")
                .await
                .unwrap_or_default();
            if matches!(state, 1 | 2) {
                active.insert(profile, (path, state));
            }
        }
    }
    let rows: Vec<_> = profiles
        .iter()
        .map(|(profile, name)| {
            let current = active.get(profile);
            json!({
                "path": profile,
                "name": name,
                "active": current.map(|(path, _)| path),
                "connecting": current.is_some_and(|(_, state)| *state == 1)
            })
        })
        .collect();
    serde_json::Value::Array(rows).to_string()
}

pub(super) async fn watch(bus: Connection, notifier: Notifier) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(MANAGER)
        .path_namespace(ROOT)
        .build()?;
    let mut stream = MessageStream::for_match_rule(rule, &bus, None).await?;
    let mut profiles = load(&bus).await;
    loop {
        notifier.publish("vpn", snapshot(&bus, &profiles).await);
        loop {
            let Some(message) = stream.next().await else {
                return Ok(());
            };
            let msg = message?;
            let header = msg.header();
            let Some(path) = header.path().map(|p| p.as_str()) else {
                continue;
            };
            if path.starts_with(SETTINGS_PATH)
                && matches!(
                    header.member().map(|m| m.as_str()),
                    Some("Updated" | "NewConnection" | "ConnectionRemoved")
                )
            {
                profiles = load(&bus).await;
                break;
            }
            if profiles.is_empty() {
                continue;
            }
            if path.starts_with(ACTIVE_BASE)
                && header
                    .member()
                    .is_some_and(|m| m.as_str() == "StateChanged")
            {
                break;
            }
            if path == ROOT
                && header
                    .member()
                    .is_some_and(|m| m.as_str() == "PropertiesChanged")
                && let Ok((_, properties, _)) =
                    msg.body()
                        .deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>()
                && properties.contains_key("ActiveConnections")
            {
                break;
            }
        }
    }
}

pub(crate) async fn toggle(bus: &Connection, path: &str, on: bool) -> zbus::Result<()> {
    let target = OwnedObjectPath::try_from(path)?;
    let auto = OwnedObjectPath::try_from("/")?;
    if on {
        bus.call_method(
            Some(MANAGER),
            ROOT,
            Some(MANAGER),
            "ActivateConnection",
            &(target, &auto, &auto),
        )
        .await?;
    } else {
        bus.call_method(
            Some(MANAGER),
            ROOT,
            Some(MANAGER),
            "DeactivateConnection",
            &(target,),
        )
        .await?;
    }
    Ok(())
}
