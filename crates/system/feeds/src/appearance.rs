use std::collections::HashMap;
use std::os::fd::BorrowedFd;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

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

/// How long the first frame waits for the colours.
const LONGEST_WAIT: Duration = Duration::from_millis(500);

pub struct AppearanceFeed {
    inbox: Inbox,
    first: Receiver<()>,
}

impl AppearanceFeed {
    pub fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (published, first) = mpsc::channel();
        thread::Builder::new()
            .name("roof-appearance".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow(outbox, published)) {
                    eprintln!("roof: the desktop's colours can't be followed: {error}");
                }
            })?;
        Ok(Self { inbox, first })
    }

    /// Waits until the colours were read, unless that takes too long.
    pub fn ready(self) -> Self {
        let _ = self.first.recv_timeout(LONGEST_WAIT);
        self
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

async fn follow(outbox: Outbox, published: Sender<()>) -> zbus::Result<()> {
    let (connection, mut signals) = subscribe().await?;
    loop {
        signals.during(publish(&connection, &outbox)).await;
        let _ = published.send(());
        signals.changed().await?;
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
