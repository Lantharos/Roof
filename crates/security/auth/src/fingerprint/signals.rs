use std::collections::HashMap;
use std::sync::mpsc::Sender;

use futures_lite::StreamExt;
use futures_lite::future::{self, Boxed};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant};

use super::{Event, Verified};
use crate::ways::Ways;

const FPRINTD: &str = "net.reactivated.Fprint";
const DEVICE: &str = "net.reactivated.Fprint.Device";
const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

pub(super) async fn account(bus: &Connection, user: String, uid: u32) -> Event {
    let ways = Ways::of(bus, uid).await;
    Event::Account {
        user,
        enrolled: ways.has("fingerprint"),
        password: ways.has("password"),
    }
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
        let message = message?;
        let Ok((interface, changed, invalidated)) =
            message
                .body()
                .deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>()
        else {
            continue;
        };
        if interface != MANAGER {
            continue;
        }
        if let Some(value) = changed.get("LidClosed") {
            if let Ok(closed) = bool::try_from(value.clone()) {
                let _ = events.send(Event::Lid(closed));
            }
        } else if invalidated.iter().any(|name| name == "LidClosed") {
            let _ = events.send(Event::Lid(lid_closed(&bus).await));
        }
    }
    Ok(())
}
