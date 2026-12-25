mod artwork;

use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_io::Timer;
use futures_lite::future;
use serde_json::{Value, json};
use zbus::OwnedVariant;
use zbus::message::Type;
use zbus::{Connection, MatchRule};

use super::Command;
pub(super) use artwork::{Artwork, Event};
use feeds::Notifier;
use status::signals::Signals;

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const BUS: &str = "org.freedesktop.DBus";
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);

type Properties = HashMap<String, OwnedVariant>;

pub(super) struct Shown {
    pub(super) media: Arc<Mutex<String>>,
    pub(super) commands: Sender<Command>,
}

pub(super) async fn follow(
    connection: Connection,
    notifier: Notifier,
    shown: Shown,
    mut artwork: Artwork,
) -> zbus::Result<()> {
    let owners = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .member("NameOwnerChanged")
        .arg0ns(ROOT)
        .build()?;
    let changes = MatchRule::builder()
        .msg_type(Type::Signal)
        .path(PATH)
        .member("PropertiesChanged")
        .build()?;
    let mut signals = Signals::follow(&connection, [owners, changes]).await?;
    let mut last_players = String::new();
    let mut last_media = String::new();
    loop {
        let players = signals.during(available(&connection, &mut artwork)).await;
        let player = players
            .iter()
            .find(|player| player["playing"] == true)
            .or(players.last())
            .unwrap_or(&Value::Null)
            .to_string();
        let players_json = Value::Array(players).to_string();
        if players_json != last_players {
            last_players.clone_from(&players_json);
            notifier.publish("players", players_json);
        }
        let changed = {
            let mut media = shown.media.lock().expect("never poisoned");
            let changed = *media != player;
            media.clone_from(&player);
            changed
        };
        if changed {
            let _ = shown.commands.send(Command::Changed);
        }
        if player != last_media {
            last_media.clone_from(&player);
            notifier.publish("media", player);
        }
        let changed = async { signals.changed().await.map(drop) };
        let covered = async {
            artwork.changed().await;
            Ok(())
        };
        future::or(changed, covered).await?;
    }
}

pub(super) async fn control(connection: &Connection, bus: &str, method: &str) {
    let interface = if method == "Raise" { ROOT } else { PLAYER };
    let _ = connection
        .call_method(Some(bus), PATH, Some(interface), method, &())
        .await;
}

async fn available(connection: &Connection, artwork: &mut Artwork) -> Vec<Value> {
    let Ok(reply) = connection
        .call_method(
            Some(BUS),
            "/org/freedesktop/DBus",
            Some(BUS),
            "ListNames",
            &(),
        )
        .await
    else {
        return Vec::new();
    };
    let names: Vec<String> = reply.body().deserialize().unwrap_or_default();
    let mut players = Vec::new();
    for name in names.iter().filter(|name| name.starts_with(PREFIX)) {
        let hung = async {
            Timer::after(REPLY_TIMEOUT).await;
            None
        };
        if let Some(player) = future::or(player(connection, artwork, name), hung).await {
            players.push(player);
        }
    }
    players
}

async fn player(connection: &Connection, artwork: &mut Artwork, bus: &str) -> Option<Value> {
    let root = all(connection, bus, ROOT).await?;
    let player = all(connection, bus, PLAYER).await?;
    if !flag(&player, "CanPlay") {
        return None;
    }
    let metadata: HashMap<String, OwnedVariant> = player
        .get("Metadata")
        .and_then(|value| value.try_clone().ok()?.try_into().ok())
        .unwrap_or_default();
    let field = |key: &str| {
        metadata
            .get(key)
            .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
            .unwrap_or_default()
    };
    let artists: Vec<String> = metadata
        .get("xesam:artist")
        .and_then(|value| value.try_clone().ok()?.try_into().ok())
        .unwrap_or_default();
    let text = |properties: &Properties, key: &str| {
        properties
            .get(key)
            .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
            .unwrap_or_default()
    };
    Some(json!({
        "bus": bus,
        "album": field("xesam:album"),
        "track": metadata.get("mpris:trackid").and_then(|v| zbus::ObjectPath::try_from(v.try_clone().ok()?).ok()).map(|id| id.to_string()),
        "length": metadata.get("mpris:length").and_then(|v| i64::try_from(v).ok()).unwrap_or_default(),
        "seek": flag(&player, "CanSeek"),
        "title": field("xesam:title"),
        "artists": artists.join(", "),
        "cover": artwork.file(&field("mpris:artUrl")).map(|path| path.to_string_lossy().into_owned()),
        "app": text(&root, "DesktopEntry"),
        "identity": text(&root, "Identity"),
        "raisable": flag(&root, "CanRaise"),
        "playing": text(&player, "PlaybackStatus") == "Playing",
        "next": flag(&player, "CanGoNext"),
        "previous": flag(&player, "CanGoPrevious"),
    }))
}

fn flag(properties: &Properties, key: &str) -> bool {
    properties
        .get(key)
        .is_some_and(|value| bool::try_from(value).unwrap_or(false))
}

async fn all(connection: &Connection, bus: &str, interface: &str) -> Option<Properties> {
    connection
        .call_method(Some(bus), PATH, Some(PROPERTIES), "GetAll", &interface)
        .await
        .ok()?
        .body()
        .deserialize()
        .ok()
}
