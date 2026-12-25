use std::collections::HashMap;
use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use serde_json::json;
use status::bus::{self, owner};
use status::signals::Signals;
use zbus::message::Type;
use zbus::{Connection, MatchRule};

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
        let (connection, signals) = zbus::block_on(subscribe())?;
        zbus::block_on(publish(&connection, &outbox));
        thread::Builder::new()
            .name("roof-appearance".into())
            .spawn(move || zbus::block_on(follow(connection, signals, outbox)))?;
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

async fn subscribe() -> zbus::Result<(Connection, Signals)> {
    let connection = bus::session().await?;
    let changed = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .path(PATH)
        .interface(PROPERTIES)
        .member("PropertiesChanged")
        .arg(0, NAME)
        .build()?;
    let signals = Signals::follow(&connection, [changed, owner(NAME)?]).await?;
    Ok((connection, signals))
}

async fn follow(connection: Connection, mut signals: Signals, outbox: Outbox) {
    while signals.changed().await.is_ok() {
        signals.during(publish(&connection, &outbox)).await;
    }
}

async fn publish(connection: &Connection, outbox: &Outbox) {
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
    outbox.send(
        "appearance",
        json!({ "accent": accent, "wallpaperAccent": wallpaper, "light": light, "dark": dark })
            .to_string(),
    );
}
