use std::collections::HashMap;

use crate::devices::BACKLIGHT;
use serde_json::{Value, json};
use zbus::{Connection, OwnedVariant};

use feeds::Notifier;
use status::bus::{changes, property};
use status::signals::Signals;

const PROFILES: &str = "org.freedesktop.UPower.PowerProfiles";
const PROFILES_PATH: &str = "/org/freedesktop/UPower/PowerProfiles";

pub(super) async fn follow_profiles(
    connection: Connection,
    notifier: Notifier,
) -> zbus::Result<()> {
    let mut signals = Signals::follow(&connection, [changes(PROFILES)?]).await?;
    loop {
        let profiles = signals.during(profiles(&connection)).await;
        notifier.publish("profiles", profiles.to_string());
        signals.changed().await?;
    }
}

async fn profiles(connection: &Connection) -> Value {
    let active = property::<String>(
        connection,
        PROFILES,
        PROFILES_PATH,
        PROFILES,
        "ActiveProfile",
    )
    .await;
    let listed: Vec<HashMap<String, OwnedVariant>> =
        property(connection, PROFILES, PROFILES_PATH, PROFILES, "Profiles")
            .await
            .unwrap_or_default();
    let names: Vec<String> = listed
        .iter()
        .filter_map(|profile| String::try_from(profile.get("Profile")?.try_clone().ok()?).ok())
        .collect();
    json!({ "active": active, "profiles": names })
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
