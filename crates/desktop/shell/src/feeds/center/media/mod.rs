mod artwork;
mod players;

use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use futures_lite::future;
use serde_json::Value;
use status::bus::tell;
use status::signals::Signals;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message};

use super::Command;
pub(super) use artwork::{Artwork, Event};
use feeds::Notifier;
pub(crate) use players::Players;

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const BUS: &str = "org.freedesktop.DBus";
const BUS_PATH: &str = "/org/freedesktop/DBus";

pub(super) struct Shown {
    pub(super) media: Arc<Mutex<String>>,
    pub(super) commands: Sender<Command>,
}

pub(super) async fn follow(
    connection: Connection,
    notifier: Notifier,
    players: Players,
    shown: Shown,
    mut artwork: Artwork,
) -> zbus::Result<()> {
    let owners = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .member("NameOwnerChanged")
        .arg0ns(ROOT)
        .build()?;
    let rules = [owners, changes(ROOT)?, changes(PLAYER)?];
    let mut signals = Signals::follow(&connection, rules).await?;
    signals.during(find(&connection, &players)).await?;
    let mut last_players = String::new();
    let mut last_media = String::new();
    loop {
        let list = players.shown(&mut artwork);
        let player = list.first().unwrap_or(&Value::Null).to_string();
        let list = Value::Array(list).to_string();
        if list != last_players {
            last_players.clone_from(&list);
            notifier.publish("players", list);
        }
        if player != last_media {
            last_media.clone_from(&player);
            shown
                .media
                .lock()
                .expect("never poisoned")
                .clone_from(&player);
            let _ = shown.commands.send(Command::Changed);
            notifier.publish("media", player);
        }
        let changed = signals.changed();
        let covered = async {
            artwork.changed().await;
            Ok(Vec::new())
        };
        for signal in future::or(changed, covered).await? {
            signals.during(hear(&connection, &players, &signal)).await;
        }
    }
}

pub(super) async fn control(connection: &Connection, bus: &str, method: &str) {
    let interface = if method == "Raise" { ROOT } else { PLAYER };
    tell(connection, bus, PATH, interface, method, &()).await;
}

fn changes(interface: &str) -> zbus::Result<MatchRule<'_>> {
    MatchRule::builder()
        .msg_type(Type::Signal)
        .path(PATH)
        .interface("org.freedesktop.DBus.Properties")
        .member("PropertiesChanged")
        .arg(0, interface)
        .build()
}

async fn find(connection: &Connection, players: &Players) -> zbus::Result<()> {
    let reply = connection
        .call_method(Some(BUS), BUS_PATH, Some(BUS), "ListNames", &())
        .await?;
    let names: Vec<String> = reply.body().deserialize()?;
    for name in names.into_iter().filter(|name| name.starts_with(PREFIX)) {
        let owner = connection
            .call_method(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &name)
            .await;
        if let Ok(owner) = owner {
            players.add(name.clone(), owner.body().deserialize()?);
            players.read(connection, &name).await;
        }
    }
    Ok(())
}

async fn hear(connection: &Connection, players: &Players, signal: &Message) {
    let owned = signal.body().deserialize::<(String, String, String)>();
    let outdated = match owned {
        Ok((name, _, owner)) => {
            players.remove(&name);
            if owner.is_empty() {
                return;
            }
            players.add(name.clone(), owner);
            vec![name]
        }
        Err(_) => players.changed(signal),
    };
    for name in outdated {
        players.read(connection, &name).await;
    }
}
