use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

use futures_lite::{StreamExt, stream};
use zbus::message::Type;
use zbus::names::OwnedUniqueName;
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant};

use super::uncached;

use crate::osd::notice::{Notice, Osd};

const NAMESPACE: &str = "org.mpris.MediaPlayer2";
const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const BUS: &str = "org.freedesktop.DBus";
const REWIND: i64 = -10_000_000;
const FORWARD: i64 = 45_000_000;

struct Player {
    name: String,
    owner: OwnedUniqueName,
    playing: bool,
}

type Known = Arc<Mutex<Vec<Player>>>;

pub(super) struct Players {
    known: Known,
}

impl Players {
    pub(super) fn follow(session: Connection) -> Self {
        let known = Known::default();
        let following = known.clone();
        thread::Builder::new()
            .name("osd-players".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow(&session, &following)) {
                    eprintln!("shell: media players can't be followed: {error}");
                }
            })
            .expect("threads start");
        Self { known }
    }

    pub(super) async fn press(&self, session: &Connection, osd: &Osd, key: &str) {
        let current = self
            .known
            .lock()
            .expect("never poisoned")
            .first()
            .map(|player| player.name.clone());
        let Some(name) = current else {
            osd.show(Notice::icon("action-unavailable"));
            return;
        };
        if let Err(error) = send(session, &name, key).await {
            eprintln!("shell: the media player didn't take the key: {error}");
        }
    }
}

async fn send(session: &Connection, name: &str, key: &str) -> zbus::Result<()> {
    let player = uncached(session, name, PATH, PLAYER).await?;
    match key {
        "play" => player.call_method("PlayPause", &()).await.map(drop),
        "pause" => player.call_method("Pause", &()).await.map(drop),
        "stop" => player.call_method("Stop", &()).await.map(drop),
        "previous" => player.call_method("Previous", &()).await.map(drop),
        "next" => player.call_method("Next", &()).await.map(drop),
        "rewind" => player.call_method("Seek", &(REWIND,)).await.map(drop),
        "forward" => player.call_method("Seek", &(FORWARD,)).await.map(drop),
        "repeat" => {
            let looping: String = player.get_property("LoopStatus").await?;
            let next = if looping == "Playlist" {
                "None"
            } else {
                "Playlist"
            };
            player
                .set_property("LoopStatus", next)
                .await
                .map_err(Into::into)
        }
        "random" => {
            let shuffled: bool = player.get_property("Shuffle").await?;
            player
                .set_property("Shuffle", !shuffled)
                .await
                .map_err(Into::into)
        }
        _ => Ok(()),
    }
}

async fn follow(session: &Connection, known: &Known) -> zbus::Result<()> {
    let owners = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .member("NameOwnerChanged")
        .arg0ns(NAMESPACE)
        .build()?;
    let changes = MatchRule::builder()
        .msg_type(Type::Signal)
        .path(PATH)
        .interface("org.freedesktop.DBus.Properties")
        .member("PropertiesChanged")
        .arg(0, PLAYER)
        .build()?;
    let mut messages = stream::or(
        MessageStream::for_match_rule(owners, session, None).await?,
        MessageStream::for_match_rule(changes, session, None).await?,
    );
    let names: Vec<String> = session
        .call_method(
            Some(BUS),
            "/org/freedesktop/DBus",
            Some(BUS),
            "ListNames",
            &(),
        )
        .await?
        .body()
        .deserialize()?;
    for name in names.iter().filter(|name| name.starts_with(PREFIX)) {
        track(session, known, name).await;
    }
    while let Some(message) = messages.next().await {
        let message = message?;
        let header = message.header();
        if header
            .member()
            .is_some_and(|member| member == "NameOwnerChanged")
        {
            let (name, _, owner): (String, String, String) = message.body().deserialize()?;
            known
                .lock()
                .expect("never poisoned")
                .retain(|player| player.name != name);
            if !owner.is_empty() {
                track(session, known, &name).await;
            }
            continue;
        }
        let Some(sender) = header.sender() else {
            continue;
        };
        let body = message.body();
        let Ok((_, changed, invalidated)) =
            body.deserialize::<(&str, HashMap<&str, OwnedVariant>, Vec<&str>)>()
        else {
            continue;
        };
        if let Some(status) = changed
            .get("PlaybackStatus")
            .and_then(|status| <&str>::try_from(status).ok())
        {
            playing_changed(known, sender.as_str(), status == "Playing");
        } else if invalidated.contains(&"PlaybackStatus") {
            let playing = is_playing(session, sender.as_str()).await;
            playing_changed(known, sender.as_str(), playing);
        }
    }
    Ok(())
}

async fn track(session: &Connection, known: &Known, name: &str) {
    let Ok(bus) = zbus::fdo::DBusProxy::new(session).await else {
        return;
    };
    let Ok(owner) = bus
        .get_name_owner(name.try_into().expect("a bus name"))
        .await
    else {
        return;
    };
    let playing = is_playing(session, name).await;
    let mut players = known.lock().expect("never poisoned");
    if players.iter().any(|player| player.name == name) {
        return;
    }
    let player = Player {
        name: name.to_owned(),
        owner,
        playing,
    };
    if players.first().is_some_and(|current| current.playing) {
        players.insert(1, player);
    } else {
        players.insert(0, player);
    }
}

async fn is_playing(session: &Connection, name: &str) -> bool {
    match uncached(session, name, PATH, PLAYER).await {
        Ok(player) => player
            .get_property::<String>("PlaybackStatus")
            .await
            .is_ok_and(|status| status == "Playing"),
        Err(_) => false,
    }
}

fn playing_changed(known: &Known, owner: &str, playing: bool) {
    let mut players = known.lock().expect("never poisoned");
    let Some(index) = players
        .iter()
        .position(|player| player.owner.as_str() == owner)
    else {
        return;
    };
    players[index].playing = playing;
    if !players[0].playing
        && let Some(playing) = players.iter().position(|player| player.playing)
    {
        let player = players.remove(playing);
        players.insert(0, player);
    }
}
