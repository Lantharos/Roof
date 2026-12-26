use std::collections::HashMap;
use std::os::fd::BorrowedFd;
use std::sync::mpsc::{self, Receiver, SyncSender};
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
        let (published, first) = mpsc::sync_channel(1);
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

async fn follow(outbox: Outbox, published: SyncSender<()>) -> zbus::Result<()> {
    let (connection, mut signals) = subscribe().await?;
    let mut sent = None;
    loop {
        if let Some(colors) = signals.during(read(&connection)).await
            && sent.as_ref() != Some(&colors)
        {
            outbox.send("appearance", colors.clone());
            sent = Some(colors);
        }
        let _ = published.try_send(());
        signals.changed().await?;
    }
}

async fn read(connection: &Connection) -> Option<String> {
    let reply = connection
        .call_method(Some(NAME), PATH, Some(PROPERTIES), "GetAll", &(NAME,))
        .await
        .ok()?;
    let properties = reply
        .body()
        .deserialize::<HashMap<String, zbus::OwnedVariant>>()
        .ok()?;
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
    let accent = text("AccentColor").filter(|accent| !accent.is_empty())?;
    let wallpaper = text("WallpaperAccentColor")?;
    let light = colors("LightColors")?;
    let dark = colors("DarkColors")?;
    Some(
        json!({ "accent": accent, "wallpaperAccent": wallpaper, "light": light, "dark": dark })
            .to_string(),
    )
}
