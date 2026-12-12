use std::collections::HashMap;

use futures_lite::{StreamExt, stream};
use serde_json::json;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant};

use super::super::bus::{changes, property};
use super::super::notifier::Notifier;

const PROFILES: &str = "org.freedesktop.UPower.PowerProfiles";
const PROFILES_PATH: &str = "/org/freedesktop/UPower/PowerProfiles";
const UPOWER: &str = "org.freedesktop.UPower";
const BACKLIGHT: &str = "org.freedesktop.UPower.KbdBacklight";
const BACKLIGHT_PATH: &str = "/org/freedesktop/UPower/KbdBacklight";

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
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(BACKLIGHT)
        .build()?;
    let owner = MatchRule::builder()
        .msg_type(Type::Signal)
        .member("NameOwnerChanged")
        .arg(0, UPOWER)
        .build()?;
    let mut messages = stream::or(
        MessageStream::for_match_rule(rule, &connection, None).await?,
        MessageStream::for_match_rule(owner, &connection, None).await?,
    );
    loop {
        let most = call::<i32>(&connection, "GetMaxBrightness")
            .await
            .unwrap_or(0);
        let level = call::<i32>(&connection, "GetBrightness").await.unwrap_or(0);
        notifier.publish(
            "keyboard",
            json!({ "available": most > 0, "level": level, "most": most }).to_string(),
        );
        if messages.next().await.is_none() {
            return Ok(());
        }
    }
}

async fn call<T: for<'de> serde::Deserialize<'de> + zbus::zvariant::Type>(
    connection: &Connection,
    method: &str,
) -> Option<T> {
    let reply = connection
        .call_method(Some(UPOWER), BACKLIGHT_PATH, Some(BACKLIGHT), method, &())
        .await
        .ok()?;
    reply.body().deserialize().ok()
}

pub(super) async fn set_backlight(connection: &Connection, level: i32) {
    let _ = connection
        .call_method(
            Some(UPOWER),
            BACKLIGHT_PATH,
            Some(BACKLIGHT),
            "SetBrightness",
            &level,
        )
        .await;
}
