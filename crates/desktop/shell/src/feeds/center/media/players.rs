use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use async_io::Timer;
use futures_lite::future;
use serde_json::{Value, json};
use status::bus::tell;
use zbus::{Connection, Message, OwnedObjectPath, OwnedVariant, Variant};

use super::artwork::Artwork;
use super::{PATH, PLAYER, ROOT};

const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const REWIND: i64 = -10_000_000;
const FORWARD: i64 = 45_000_000;
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);
const KEPT: [&str; 11] = [
    "CanGoNext",
    "CanGoPrevious",
    "CanPlay",
    "CanRaise",
    "CanSeek",
    "DesktopEntry",
    "Identity",
    "LoopStatus",
    "Metadata",
    "PlaybackStatus",
    "Shuffle",
];

type Properties = HashMap<String, OwnedVariant>;

struct Player {
    name: String,
    owner: String,
    properties: Properties,
}

/// The media players on the bus, the one the media keys control first.
#[derive(Clone, Default)]
pub(crate) struct Players(Arc<Mutex<Vec<Player>>>);

impl Players {
    /// Sends a media key to the current player, and returns whether there is one.
    pub(crate) async fn press(&self, connection: &Connection, key: &str) -> bool {
        let current = self.lock().first().map(|player| {
            let repeats = player.text("LoopStatus") == "Playlist";
            (player.name.clone(), repeats, player.flag("Shuffle"))
        });
        let Some((name, repeats, shuffles)) = current else {
            return false;
        };
        let name = name.as_str();
        let call = async |method: &str| tell(connection, name, PATH, PLAYER, method, &()).await;
        let seek =
            async |offset: i64| tell(connection, name, PATH, PLAYER, "Seek", &(offset,)).await;
        let set = async |property: &str, value: Variant<'_>| {
            let body = (PLAYER, property, value);
            tell(connection, name, PATH, PROPERTIES, "Set", &body).await;
        };
        match key {
            "play" => call("PlayPause").await,
            "pause" => call("Pause").await,
            "stop" => call("Stop").await,
            "previous" => call("Previous").await,
            "next" => call("Next").await,
            "rewind" => seek(REWIND).await,
            "forward" => seek(FORWARD).await,
            "repeat" => {
                let next = if repeats { "None" } else { "Playlist" };
                set("LoopStatus", Variant::from(next)).await;
            }
            "random" => set("Shuffle", Variant::from(!shuffles)).await,
            _ => {}
        }
        true
    }

    pub(super) fn shown(&self, artwork: &mut Artwork) -> Vec<Value> {
        self.lock()
            .iter()
            .filter(|player| player.flag("CanPlay"))
            .map(|player| player.json(artwork))
            .collect()
    }

    pub(super) fn add(&self, name: String, owner: String) {
        let mut players = self.lock();
        let playing = players.first().is_some_and(Player::playing);
        let player = Player {
            name,
            owner,
            properties: Properties::new(),
        };
        players.insert(usize::from(playing), player);
    }

    pub(super) fn remove(&self, name: &str) {
        self.lock().retain(|player| player.name != name);
    }

    pub(super) async fn read(&self, connection: &Connection, name: &str) {
        let hung = async {
            Timer::after(REPLY_TIMEOUT).await;
            None
        };
        let Some(properties) = future::or(properties(connection, name), hung).await else {
            return;
        };
        let mut players = self.lock();
        if let Some(player) = players.iter_mut().find(|player| player.name == name) {
            player.properties = properties;
        }
        put_playing_first(&mut players);
    }

    /// Takes over what a player says has changed, and names the players to read again.
    pub(super) fn changed(&self, signal: &Message) -> Vec<String> {
        let header = signal.header();
        let body = signal.body();
        let (Some(owner), Ok((_, changed, invalidated))) = (
            header.sender(),
            body.deserialize::<(&str, HashMap<&str, OwnedVariant>, Vec<&str>)>(),
        ) else {
            return Vec::new();
        };
        let mut players = self.lock();
        let mut outdated = Vec::new();
        for player in players
            .iter_mut()
            .filter(|player| player.owner == owner.as_str())
        {
            if player.properties.is_empty() || invalidated.iter().any(|name| KEPT.contains(name)) {
                outdated.push(player.name.clone());
                continue;
            }
            for (name, value) in &changed {
                if KEPT.contains(name) {
                    player.properties.insert((*name).into(), value.clone());
                }
            }
        }
        put_playing_first(&mut players);
        outdated
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Player>> {
        self.0.lock().expect("never poisoned")
    }
}

impl Player {
    fn text(&self, name: &str) -> &str {
        self.properties
            .get(name)
            .and_then(|value| value.try_into().ok())
            .unwrap_or_default()
    }

    fn flag(&self, name: &str) -> bool {
        self.properties
            .get(name)
            .is_some_and(|value| bool::try_from(value).unwrap_or(false))
    }

    fn playing(&self) -> bool {
        self.text("PlaybackStatus") == "Playing"
    }

    fn json(&self, artwork: &mut Artwork) -> Value {
        let metadata: Properties = self
            .properties
            .get("Metadata")
            .and_then(|value| value.clone().try_into().ok())
            .unwrap_or_default();
        let text = |name: &str| {
            metadata
                .get(name)
                .and_then(|value| <&str>::try_from(value).ok())
                .unwrap_or_default()
        };
        let artists: Vec<String> = metadata
            .get("xesam:artist")
            .and_then(|value| value.clone().try_into().ok())
            .unwrap_or_default();
        let track: Option<OwnedObjectPath> = metadata
            .get("mpris:trackid")
            .and_then(|value| value.clone().try_into().ok());
        json!({
            "bus": self.name,
            "album": text("xesam:album"),
            "track": track.map(|track| track.to_string()),
            "length": metadata.get("mpris:length").and_then(|length| i64::try_from(length).ok()).unwrap_or_default(),
            "seek": self.flag("CanSeek"),
            "title": text("xesam:title"),
            "artists": artists.join(", "),
            "cover": artwork.file(text("mpris:artUrl")).map(|path| path.to_string_lossy().into_owned()),
            "app": self.text("DesktopEntry"),
            "identity": self.text("Identity"),
            "raisable": self.flag("CanRaise"),
            "playing": self.playing(),
            "next": self.flag("CanGoNext"),
            "previous": self.flag("CanGoPrevious"),
        })
    }
}

fn put_playing_first(players: &mut [Player]) {
    if !players.first().is_some_and(Player::playing)
        && let Some(playing) = players.iter().position(Player::playing)
    {
        players[..=playing].rotate_right(1);
    }
}

async fn properties(connection: &Connection, name: &str) -> Option<Properties> {
    let mut properties = Properties::new();
    for interface in [ROOT, PLAYER] {
        let reply = connection
            .call_method(Some(name), PATH, Some(PROPERTIES), "GetAll", &interface)
            .await
            .ok()?;
        properties.extend(reply.body().deserialize::<Properties>().ok()?);
    }
    properties.retain(|name, _| KEPT.contains(&name.as_str()));
    Some(properties)
}
