use std::collections::HashMap;
use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use futures_lite::StreamExt;
use serde_json::json;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use crate::outbox::{self, Inbox, Outbox};

const NAME: &str = "com.lantharos.Roof.Appearance";
const PATH: &str = "/com/lantharos/Roof/Appearance";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

pub struct AppearanceFeed {
    inbox: Inbox,
}

impl AppearanceFeed {
    pub fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (connection, changes) = zbus::block_on(subscribe())?;
        let mut sent = String::new();
        zbus::block_on(publish(&connection, &outbox, &mut sent));
        thread::Builder::new()
            .name("roof-appearance".into())
            .spawn(move || zbus::block_on(follow(connection, changes, outbox, sent)))?;
        Ok(Self { inbox })
    }
}

impl Feed for AppearanceFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }
}

type Changes = futures_lite::stream::Or<MessageStream, MessageStream>;

async fn subscribe() -> zbus::Result<(Connection, Changes)> {
    let connection = Connection::session().await?;
    let changed = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .path(PATH)
        .interface(PROPERTIES)
        .member("PropertiesChanged")
        .arg(0, NAME)
        .build()?;
    let owner = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.DBus")
        .member("NameOwnerChanged")
        .arg(0, NAME)
        .build()?;
    let changes = MessageStream::for_match_rule(changed, &connection, None)
        .await?
        .or(MessageStream::for_match_rule(owner, &connection, None).await?);
    Ok((connection, changes))
}

async fn follow(connection: Connection, mut changes: Changes, outbox: Outbox, mut sent: String) {
    while changes.next().await.is_some() {
        publish(&connection, &outbox, &mut sent).await;
    }
}

async fn publish(connection: &Connection, outbox: &Outbox, sent: &mut String) {
    let Ok(reply) = connection
        .call_method(Some(NAME), PATH, Some(PROPERTIES), "GetAll", &(NAME,))
        .await
    else {
        return;
    };
    let Ok(properties) = reply
        .body()
        .deserialize::<HashMap<String, zbus::OwnedVariant>>()
    else {
        return;
    };
    let text = |name: &str| {
        properties
            .get(name)
            .and_then(|value| String::try_from(value.clone()).ok())
    };
    let colors = |name: &str| {
        properties
            .get(name)
            .and_then(|value| HashMap::<String, String>::try_from(value.clone()).ok())
    };
    let (Some(accent), Some(wallpaper), Some(light), Some(dark)) = (
        text("AccentColor"),
        text("WallpaperAccentColor"),
        colors("LightColors"),
        colors("DarkColors"),
    ) else {
        return;
    };
    if accent.is_empty() {
        return;
    }
    let appearance =
        json!({ "accent": accent, "wallpaperAccent": wallpaper, "light": light, "dark": dark })
            .to_string();
    if appearance != *sent {
        sent.clone_from(&appearance);
        outbox.send("appearance", appearance);
    }
}
