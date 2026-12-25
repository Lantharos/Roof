use std::collections::HashMap;

use serde_json::{Value, json};
use zbus::{Connection, Message, ObjectPath, OwnedObjectPath, OwnedVariant};

use super::super::objects::{Objects, property};
use super::{ACTIVE, NAME, PROFILE, ROOT};

const CONNECTING: u32 = 1;
const CONNECTED: u32 = 2;

type Settings = HashMap<String, HashMap<String, OwnedVariant>>;

/// The names of the saved connections that are VPNs, and `None` for the others.
#[derive(Default)]
pub(super) struct Profiles(HashMap<String, Option<String>>);

impl Profiles {
    /// Reads the names of new connections.
    pub(super) async fn refresh(&mut self, connection: &Connection, objects: &mut Objects) {
        self.0
            .retain(|path, _| objects.get(path, PROFILE).is_some());
        let new: Vec<String> = objects
            .having(PROFILE)
            .filter(|(path, _)| !self.0.contains_key(*path))
            .map(|(path, _)| path.to_owned())
            .collect();
        for path in new {
            let name = objects.during(vpn(connection, &path)).await;
            self.0.insert(path, name);
        }
    }

    pub(super) fn forget(&mut self, updated: &[Message]) {
        for signal in updated {
            if let Some(path) = signal.header().path() {
                self.0.remove(path.as_str());
            }
        }
    }

    pub(super) fn shown(&self, objects: &Objects) -> Value {
        let active: HashMap<&str, (&str, u32)> = objects
            .having(ACTIVE)
            .filter_map(|(path, active)| {
                let profile = property::<&ObjectPath>(active, "Connection")?;
                let state = property(active, "State")?;
                matches!(state, CONNECTING | CONNECTED).then(|| (profile.as_str(), (path, state)))
            })
            .collect();
        let mut rows: Vec<(&str, &str)> = self
            .0
            .iter()
            .filter_map(|(path, name)| Some((name.as_deref()?, path.as_str())))
            .collect();
        rows.sort_unstable();
        rows.into_iter()
            .map(|(name, profile)| {
                let current = active.get(profile);
                json!({
                    "path": profile,
                    "name": name,
                    "active": current.map(|(path, _)| path),
                    "connecting": current.is_some_and(|(_, state)| *state == CONNECTING),
                })
            })
            .collect()
    }
}

async fn vpn(connection: &Connection, profile: &str) -> Option<String> {
    let reply = connection
        .call_method(Some(NAME), profile, Some(PROFILE), "GetSettings", &())
        .await
        .ok()?;
    let mut settings: Settings = reply.body().deserialize().ok()?;
    let mut entry = settings.remove("connection")?;
    let mut text = |name| String::try_from(entry.remove(name)?).ok();
    matches!(text("type")?.as_str(), "vpn" | "wireguard").then(|| text("id"))?
}

pub(in crate::feeds) async fn toggle(bus: &Connection, path: &str, on: bool) -> zbus::Result<()> {
    let target = OwnedObjectPath::try_from(path)?;
    let auto = OwnedObjectPath::try_from("/")?;
    if on {
        bus.call_method(
            Some(NAME),
            ROOT,
            Some(NAME),
            "ActivateConnection",
            &(target, &auto, &auto),
        )
        .await?;
    } else {
        bus.call_method(
            Some(NAME),
            ROOT,
            Some(NAME),
            "DeactivateConnection",
            &(target,),
        )
        .await?;
    }
    Ok(())
}
