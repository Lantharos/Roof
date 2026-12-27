use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_channel::Receiver;
use futures_lite::future;
use serde::Deserialize;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message};

use feeds::Notifier;
use feeds::bus::{Bus, watch_on};
use status::bus::{Signals, owner};

const NAME: &str = "com.lantharos.Calendar1";
const PATH: &str = "/com/lantharos/Calendar1";
const DAY: Duration = Duration::from_secs(86_400);
const BEHIND: u32 = 62;
const AHEAD: u32 = 400;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
enum Change {
    Create {
        event: Value,
    },
    Update {
        id: String,
        version: String,
        scope: String,
        event: Value,
    },
    Delete {
        id: String,
        version: String,
        scope: String,
    },
}

#[derive(Deserialize)]
pub(super) struct Request {
    request: u32,
    #[serde(flatten)]
    change: Change,
}

pub(super) fn watch(notifier: Notifier, requests: Receiver<Request>) {
    watch_on(
        Bus::Session,
        "calendar",
        notifier,
        async move |connection, notifier| {
            future::or(
                future::or(follow(&connection, &notifier), ring(&connection, &notifier)),
                answer(&connection, &notifier, requests),
            )
            .await
        },
    );
}

async fn answer(
    connection: &Connection,
    notifier: &Notifier,
    requests: Receiver<Request>,
) -> zbus::Result<()> {
    while let Ok(Request { request, change }) = requests.recv().await {
        let problem = apply(connection, change).await.err().map(|error| {
            eprintln!("roof: changing the calendar: {error}");
            problem(&error)
        });
        notifier.publish(
            "calendar-answer",
            json!({ "request": request, "problem": problem }).to_string(),
        );
    }
    Ok(())
}

async fn apply(connection: &Connection, change: Change) -> zbus::Result<()> {
    match change {
        Change::Create { event } => call(connection, "CreateEvent", &event.to_string()).await,
        Change::Update {
            id,
            version,
            scope,
            event,
        } => {
            let body = (id, version, scope, event.to_string());
            call(connection, "UpdateEvent", &body).await
        }
        Change::Delete { id, version, scope } => {
            call(connection, "DeleteEvent", &(id, version, scope)).await
        }
    }
    .map(drop)
}

async fn call<B>(connection: &Connection, method: &str, body: &B) -> zbus::Result<Message>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    connection
        .call_method(Some(NAME), PATH, Some(NAME), method, body)
        .await
}

fn problem(error: &zbus::Error) -> String {
    let name = match error {
        zbus::Error::MethodError(name, ..) => name.rsplit('.').next().unwrap_or_default(),
        _ => "Failed",
    };
    name[..1].to_ascii_lowercase() + &name[1..]
}

async fn follow(connection: &Connection, notifier: &Notifier) -> zbus::Result<()> {
    let changed = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(NAME)
        .member("Changed")
        .build()?;
    let signals = Signals::follow(connection, [changed, owner(NAME)?]).await?;
    loop {
        if let Some(json) = load(connection).await {
            notifier.publish("calendar", json);
        }
        signals.changed().await?;
    }
}

async fn ring(connection: &Connection, notifier: &Notifier) -> zbus::Result<()> {
    let ringing = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(NAME)
        .member("Ringing")
        .build()?;
    let signals = Signals::follow(connection, [ringing, owner(NAME)?]).await?;
    loop {
        if let Some(alerts) = ask(connection, "Alerts", &()).await {
            notifier.announce("calendar-alerts", alerts.to_string());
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
    let reply = call(connection, method, body).await.ok()?;
    let text: String = reply.body().deserialize().ok()?;
    serde_json::from_str(&text).ok()
}
