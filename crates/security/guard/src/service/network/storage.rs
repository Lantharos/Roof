use std::collections::HashMap;
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Proxy, Variant};

use super::{Profile, Values, string};

const NAME: &str = "org.freedesktop.secrets";
const SERVICE: &str = "org.freedesktop.Secret.Service";
const COLLECTION: &str = "/org/freedesktop/secrets/aliases/default";
const BASE: &str = "/org/freedesktop/secrets";
const ITEM: &str = "org.freedesktop.Secret.Item";
const SESSION: &str = "org.freedesktop.Secret.Session";
const SCHEMA: &str = "org.freedesktop.NetworkManager.Connection";
const KEY: &str = "setting-key";
const SETTING: &str = "setting-name";
const UUID: &str = "connection-uuid";
type Secret = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

async fn service(bus: &Connection) -> zbus::Result<Proxy<'_>> {
    Proxy::new(bus, NAME, BASE, SERVICE).await
}

async fn items(
    store: &Proxy<'_>,
    uuid: &str,
    setting: Option<&str>,
) -> zbus::Result<Vec<OwnedObjectPath>> {
    let mut attrs = HashMap::from([("xdg:schema", SCHEMA), (UUID, uuid)]);
    if let Some(group) = setting {
        attrs.insert(SETTING, group);
    }
    let (open, locked): (Vec<OwnedObjectPath>, Vec<OwnedObjectPath>) =
        store.call("SearchItems", &(attrs,)).await?;
    if !locked.is_empty() {
        return Err(zbus::Error::Failure(
            "org.freedesktop.Secret.Error.IsLocked".into(),
        ));
    }
    Ok(open)
}

async fn session<'a>(store: &Proxy<'a>) -> zbus::Result<Proxy<'a>> {
    let (_, path): (OwnedVariant, OwnedObjectPath) = store
        .call("OpenSession", &("plain", Variant::from("")))
        .await?;
    Proxy::new(store.connection(), NAME, path, SESSION).await
}

pub(super) async fn read(bus: &Connection, uuid: &str, setting: &str) -> zbus::Result<Values> {
    let store = service(bus).await?;
    let paths = items(&store, uuid, Some(setting)).await?;
    if paths.is_empty() {
        return Ok(Values::new());
    }
    let session = session(&store).await?;
    let secrets: zbus::Result<HashMap<OwnedObjectPath, Secret>> =
        store.call("GetSecrets", &(paths, session.path())).await;
    let _: zbus::Result<()> = session.call("Close", &()).await;
    let mut result = Values::new();
    for (path, (_, _, value, _)) in secrets? {
        let item = Proxy::new(bus, NAME, path, ITEM).await?;
        let mut attrs: Values = item.get_property("Attributes").await?;
        if let Some(key) = attrs.remove(KEY)
            && let Ok(secret) = String::from_utf8(value)
        {
            result.insert(key, secret);
        }
    }
    Ok(result)
}

fn saved(profile: &Profile) -> HashMap<(String, String), String> {
    let mut result = HashMap::new();
    for (group, fields) in profile {
        if group == "vpn" {
            let data = super::dictionary(fields, "data");
            for (key, value) in super::dictionary(fields, "secrets") {
                if data.get(&format!("{key}-flags")).is_some_and(|v| v == "1") {
                    result.insert((group.clone(), key), value);
                }
            }
        } else {
            for (key, value) in fields {
                let flags = if key.starts_with("wep-key") {
                    "wep-key-flags".to_owned()
                } else {
                    format!("{key}-flags")
                };
                if fields.get(&flags).and_then(|f| u32::try_from(f).ok()) == Some(1)
                    && let Ok(secret) = <&str>::try_from(value)
                    && !secret.is_empty()
                {
                    result.insert((group.clone(), key.clone()), secret.to_owned());
                }
            }
        }
    }
    result
}

pub(super) async fn update(bus: &Connection, profile: &Profile, remove: bool) -> zbus::Result<()> {
    let details = profile.get("connection").ok_or(zbus::Error::MissingField)?;
    let uuid = string(details, "uuid")
        .filter(|s| !s.is_empty())
        .ok_or(zbus::Error::MissingField)?;
    let store = service(bus).await?;
    let existing = items(&store, uuid, None).await?;
    let changed = if remove {
        HashMap::new()
    } else {
        saved(profile)
    };
    if !changed.is_empty() {
        let collection =
            Proxy::new(bus, NAME, COLLECTION, "org.freedesktop.Secret.Collection").await?;
        let session = session(&store).await?;
        let write = async {
            for ((setting, key), value) in &changed {
                let attrs = HashMap::from([
                    ("xdg:schema", SCHEMA),
                    (UUID, uuid),
                    (SETTING, setting.as_str()),
                    (KEY, key.as_str()),
                ]);
                let label = format!(
                    "{} · {setting} · {key}",
                    string(details, "id").unwrap_or(uuid)
                );
                let props = HashMap::from([
                    ("org.freedesktop.Secret.Item.Label", Variant::from(label)),
                    (
                        "org.freedesktop.Secret.Item.Attributes",
                        Variant::from(attrs),
                    ),
                ]);
                let secret = (
                    session.path(),
                    Vec::<u8>::new(),
                    value.as_bytes(),
                    "text/plain",
                );
                let (_, prompt): (OwnedObjectPath, OwnedObjectPath) = collection
                    .call("CreateItem", &(props, secret, true))
                    .await?;
                if prompt.as_str() != "/" {
                    return Err(zbus::Error::Failure(
                        "org.freedesktop.Secret.Error.IsLocked".into(),
                    ));
                }
            }
            zbus::Result::Ok(())
        }
        .await;
        let _: zbus::Result<()> = session.call("Close", &()).await;
        write?;
    }
    for path in existing {
        let item = Proxy::new(bus, NAME, path, ITEM).await?;
        let mut attrs: Values = item.get_property("Attributes").await?;
        if let (Some(setting), Some(key)) = (attrs.remove(SETTING), attrs.remove(KEY))
            && !changed.contains_key(&(setting, key))
        {
            let _: OwnedObjectPath = item.call("Delete", &()).await?;
        }
    }
    Ok(())
}
