use async_io::Async;
use futures_lite::future;
use serde_json::json;
use settings::{Snapshot, Watcher};
use zbus::Connection;

use feeds::Notifier;
use status::bus::{changes, owner, property};
use status::signals::Signals;

const NIGHT_LIGHT: &str = "com.lantharos.Settings.NightLight";
const NIGHT_LIGHT_PATH: &str = "/com/lantharos/Settings/NightLight";
const ENABLED: &str = "/com/lantharos/luft/night-light/enabled";
const AUTOMATIC: &str = "/com/lantharos/luft/night-light/schedule-automatic";
const FROM: &str = "/com/lantharos/luft/night-light/schedule-from";
const TO: &str = "/com/lantharos/luft/night-light/schedule-to";

pub(super) async fn follow(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let settings = Async::new(Watcher::new()?)?;
    let rules = [changes(NIGHT_LIGHT)?, owner(NIGHT_LIGHT)?];
    let mut signals = Signals::follow(&connection, rules).await?;
    loop {
        let state = signals.during(state(&connection)).await;
        notifier.publish("nightLight", state.to_string());
        let changed = async { signals.changed().await.map(drop) };
        let configured = async {
            settings.readable().await?;
            settings.get_ref().drain();
            Ok(())
        };
        future::or(changed, configured).await?;
    }
}

async fn state(connection: &Connection) -> serde_json::Value {
    let read = |name: &'static str| {
        property::<f64>(connection, NIGHT_LIGHT, NIGHT_LIGHT_PATH, NIGHT_LIGHT, name)
    };
    let Some(sunrise) = read("Sunrise").await else {
        return json!({ "available": false });
    };
    let sunset = read("Sunset").await.unwrap_or(-1.0);
    let flag = |name: &'static str| {
        property::<bool>(connection, NIGHT_LIGHT, NIGHT_LIGHT_PATH, NIGHT_LIGHT, name)
    };
    let settings = Snapshot::current();
    let follows_sun = settings.flag(AUTOMATIC, true) && sunrise >= 0.0 && sunset >= 0.0;
    let (from, to) = if follows_sun {
        (sunset, sunrise)
    } else {
        (settings.number(FROM, 20.0), settings.number(TO, 6.0))
    };
    json!({
        "available": true,
        "enabled": settings.flag(ENABLED, false),
        "active": flag("NightLightActive").await.unwrap_or(false),
        "paused": flag("DisabledUntilTomorrow").await.unwrap_or(false),
        "sun": follows_sun,
        "from": from,
        "to": to,
    })
}

pub(super) async fn pause(connection: &Connection, paused: bool) {
    let _ = connection
        .call_method(
            Some(NIGHT_LIGHT),
            NIGHT_LIGHT_PATH,
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &(
                NIGHT_LIGHT,
                "DisabledUntilTomorrow",
                zbus::Variant::from(paused),
            ),
        )
        .await;
}
