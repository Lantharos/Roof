use std::collections::HashMap;
use std::sync::mpsc::Sender;

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath, OwnedVariant};

use super::{Brightness, Light};

const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

pub(super) async fn follow(sender: &Sender<Brightness>) -> zbus::Result<()> {
    let system = Connection::system().await?;
    let path: OwnedObjectPath = system
        .call_method(
            Some(LOGIN),
            LOGIN_PATH,
            Some(MANAGER),
            "GetSession",
            &std::env::var("XDG_SESSION_ID").unwrap_or_default(),
        )
        .await?
        .body()
        .deserialize()?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .path(path.as_ref())
        .interface(PROPERTIES)
        .member("PropertiesChanged")
        .build()?;
    let mut changes = MessageStream::for_match_rule(rule, &system, None).await?;
    let active: OwnedVariant = system
        .call_method(
            Some(LOGIN),
            path.as_ref(),
            Some(PROPERTIES),
            "Get",
            &(SESSION, "Active"),
        )
        .await?
        .body()
        .deserialize()?;
    let send = |active| {
        sender
            .send(Brightness::Light(Light::SessionActive(active)))
            .is_ok()
    };
    if !send(bool::try_from(active).unwrap_or(true)) {
        return Ok(());
    }
    while let Some(signal) = changes.next().await {
        let (_, changed, _): (String, HashMap<String, OwnedVariant>, Vec<String>) =
            signal?.body().deserialize()?;
        let active = changed
            .get("Active")
            .and_then(|value| bool::try_from(value.try_clone().ok()?).ok());
        if let Some(active) = active
            && !send(active)
        {
            return Ok(());
        }
    }
    Ok(())
}
