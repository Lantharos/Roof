use std::sync::mpsc::Sender;

use futures_lite::StreamExt;
use futures_lite::future::{self, Boxed};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant};

use super::{Event, Verified};

const FPRINTD: &str = "net.reactivated.Fprint";
const DEVICE: &str = "net.reactivated.Fprint.Device";
const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const SIGN_IN: &str = "com.lantharos.SignIn1";
const SIGN_IN_PATH: &str = "/com/lantharos/SignIn1";
const WITHOUT_SERVICE: [&str; 2] = ["fingerprint", "password"];

pub(super) async fn enrolled(bus: &Connection, uid: u32) -> (bool, bool) {
    let asked = bus
        .call_method(Some(SIGN_IN), SIGN_IN_PATH, Some(SIGN_IN), "Ways", &uid)
        .await
        .and_then(|reply| reply.body().deserialize::<Vec<String>>());
    let ways = asked
        .inspect_err(|error| {
            eprintln!("roof-lock: couldn't ask how this account signs in: {error}")
        })
        .ok()
        .filter(|ways| !ways.is_empty())
        .unwrap_or_else(|| WITHOUT_SERVICE.map(String::from).to_vec());
    let has = |way: &str| ways.iter().any(|known| known == way);
    (has("fingerprint"), has("password"))
}

pub(super) async fn lid_closed(bus: &Connection) -> bool {
    let reply = bus
        .call_method(
            Some(LOGIN),
            LOGIN_PATH,
            Some(PROPERTIES),
            "Get",
            &(MANAGER, "LidClosed"),
        )
        .await;
    reply
        .ok()
        .and_then(|reply| reply.body().deserialize::<OwnedVariant>().ok())
        .and_then(|value| bool::try_from(value).ok())
        .unwrap_or(false)
}

pub(super) async fn follow(bus: &Connection, events: &Sender<Event>) -> zbus::Result<()> {
    let watches: [Boxed<zbus::Result<()>>; 3] = [
        Box::pin(verify_results(bus.clone(), events.clone())),
        Box::pin(sleeps(bus.clone(), events.clone())),
        Box::pin(lid(bus.clone(), events.clone())),
    ];
    let [first, second, third] = watches;
    future::or(first, future::or(second, third)).await
}

async fn signals(bus: &Connection, rule: MatchRule<'static>) -> zbus::Result<MessageStream> {
    MessageStream::for_match_rule(rule, bus, None).await
}

async fn verify_results(bus: Connection, events: Sender<Event>) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(FPRINTD)
        .interface(DEVICE)
        .member("VerifyStatus")
        .build()?;
    let mut results = signals(&bus, rule).await?;
    while let Some(message) = results.next().await {
        let (result, _done) = message?.body().deserialize::<(String, bool)>()?;
        if let Some(verified) = Verified::from_result(&result) {
            let _ = events.send(Event::Verified(verified));
        }
    }
    Ok(())
}

async fn sleeps(bus: Connection, events: Sender<Event>) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .interface(MANAGER)
        .member("PrepareForSleep")
        .build()?;
    let mut sleeps = signals(&bus, rule).await?;
    while let Some(message) = sleeps.next().await {
        let sleeping = message?.body().deserialize::<bool>()?;
        let _ = events.send(Event::Sleeping(sleeping));
    }
    Ok(())
}

async fn lid(bus: Connection, events: Sender<Event>) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .path(LOGIN_PATH)
        .interface(PROPERTIES)
        .member("PropertiesChanged")
        .build()?;
    let mut changes = signals(&bus, rule).await?;
    while let Some(message) = changes.next().await {
        message?;
        let _ = events.send(Event::Lid(lid_closed(&bus).await));
    }
    Ok(())
}
