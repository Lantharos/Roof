use std::collections::HashMap;

use crate::devices::BACKLIGHT;
use futures_lite::StreamExt;
use serde_json::json;
use zbus::{Connection, OwnedVariant};

use feeds::Notifier;
use status::bus::{changes, property};

const PROFILES: &str = "org.freedesktop.UPower.PowerProfiles";
const PROFILES_PATH: &str = "/org/freedesktop/UPower/PowerProfiles";

pub(super) async fn follow_profiles(
    connection: Connection,
    notifier: Notifier,
) -> zbus::Result<()> {
    let mut stream = changes(&connection, PROFILES).await?;
    loop {
        let active = property::<String>(
            &connection,
            PROFILES,
            PROFILES_PATH,
            PROFILES,
            "ActiveProfile",
        )
        .await;
        let listed: Vec<HashMap<String, OwnedVariant>> =
            property(&connection, PROFILES, PROFILES_PATH, PROFILES, "Profiles")
                .await
                .unwrap_or_default();
        let names: Vec<String> = listed
            .iter()
            .filter_map(|profile| String::try_from(profile.get("Profile")?.try_clone().ok()?).ok())
            .collect();
        notifier.publish(
            "profiles",
            json!({ "active": active, "profiles": names }).to_string(),
        );
        if stream.next().await.is_none() {
            return Ok(());
        }
    }
}

pub(super) async fn set_profile(connection: &Connection, profile: &str) {
    let _ = connection
        .call_method(
            Some(PROFILES),
            PROFILES_PATH,
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &(PROFILES, "ActiveProfile", zbus::Variant::from(profile)),
        )
        .await;
}

pub(super) async fn follow_backlight(
    connection: Connection,
    notifier: Notifier,
) -> zbus::Result<()> {
    BACKLIGHT
        .watch(&connection, |state| {
            let steps = state.number("Steps");
            let level = state.number("Brightness");
            notifier.publish(
                "keyboard",
                json!({ "available": steps > 1, "level": level, "steps": steps }).to_string(),
            );
        })
        .await
}

pub(super) async fn set_backlight(session: &Connection, level: i32) {
    if let Ok(light) = BACKLIGHT.proxy(session).await {
        let _ = light.set_property("Brightness", level).await;
    }
}
