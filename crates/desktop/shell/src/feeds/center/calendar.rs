use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule};

use feeds::Notifier;
use feeds::bus::{Bus, watch_on};
use status::bus::owner;
use status::signals::Signals;

const NAME: &str = "com.lantharos.Calendar1";
const PATH: &str = "/com/lantharos/Calendar1";
const DAY: Duration = Duration::from_secs(86_400);
const BEHIND: u32 = 62;
const AHEAD: u32 = 400;

pub(crate) fn watch(notifier: Notifier) {
    watch_on(Bus::Session, "calendar", notifier, follow);
}

async fn follow(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let changed = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(NAME)
        .member("Changed")
        .build()?;
    let mut signals = Signals::follow(&connection, [changed, owner(NAME)?]).await?;
    loop {
        if let Some(json) = signals.during(load(&connection)).await {
            notifier.publish("calendar", json);
        }
        signals.changed().await?;
    }
}

async fn load(connection: &Connection) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    let start = now.saturating_sub(DAY * BEHIND).as_millis() as i64;
    let end = (now + DAY * AHEAD).as_millis() as i64;
    let calendars = ask(connection, "Calendars", &()).await?;
    let events = ask(connection, "Events", &(start, end)).await?;
    Some(json!({ "calendars": calendars, "events": events }).to_string())
}

async fn ask<B>(connection: &Connection, method: &str, body: &B) -> Option<Value>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let reply = connection
        .call_method(Some(NAME), PATH, Some(NAME), method, body)
        .await
        .ok()?;
    let text: String = reply.body().deserialize().ok()?;
    serde_json::from_str(&text).ok()
}
