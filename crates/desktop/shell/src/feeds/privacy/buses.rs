use std::collections::HashMap;
use std::thread;

use async_channel::{Receiver, Sender};
use futures_lite::future;
use status::bus::{self, owner};
use status::signals::Signals;
use zbus::fdo::DBusProxy;
use zbus::message::Type;
use zbus::names::BusName;
use zbus::{Connection, MatchRule, OwnedVariant, Proxy};

use super::board::{Board, Share};

const GUARD: &str = "com.lantharos.Roof";
const SHARING_PATH: &str = "/com/lantharos/Roof/Sharing";
const SHARING: &str = "com.lantharos.Roof.Sharing";
const SPEECH: &str = "com.lantharos.Speech1";

/// Follows what apps share through Roof's guard, and which process records
/// for dictation, on a thread of their own. Sending a share stops it.
pub(super) fn watch(board: Board) -> Sender<String> {
    let (shares, stopped) = async_channel::unbounded();
    thread::Builder::new()
        .name("roof-privacy-buses".into())
        .spawn(move || lost(zbus::block_on(follow(&board, stopped))))
        .expect("threads start");
    shares
}

async fn follow(board: &Board, stopped: Receiver<String>) -> zbus::Result<()> {
    let bus = bus::session().await?;
    let sharing = async { lost(follow_sharing(&bus, board).await) };
    let speech = async { lost(follow_speech(&bus, board).await) };
    let stopping = async {
        while let Ok(share) = stopped.recv().await {
            let answer = bus
                .call_method(
                    Some(GUARD),
                    SHARING_PATH,
                    Some(SHARING),
                    "Revoke",
                    &(&share,),
                )
                .await;
            if let Err(error) = answer {
                eprintln!("shell: sharing {share} didn't stop: {error}");
            }
        }
    };
    future::zip(future::zip(sharing, speech), stopping).await;
    Ok(())
}

fn lost(followed: zbus::Result<()>) {
    if let Err(error) = followed {
        eprintln!("shell: the privacy indicator lost a source: {error}");
    }
}

fn text(entry: &HashMap<String, OwnedVariant>, key: &str) -> String {
    entry
        .get(key)
        .and_then(|value| String::try_from(value.clone()).ok())
        .unwrap_or_default()
}

async fn shares(sharing: &Proxy<'_>) -> Vec<Share> {
    let listed: zbus::Result<Vec<HashMap<String, OwnedVariant>>> = sharing.call("Uses", &()).await;
    listed
        .unwrap_or_default()
        .iter()
        .map(|entry| Share {
            id: text(entry, "id"),
            app: text(entry, "app"),
            kind: text(entry, "kind"),
        })
        .collect()
}

async fn follow_sharing(bus: &Connection, board: &Board) -> zbus::Result<()> {
    let sharing = Proxy::new(bus, GUARD, SHARING_PATH, SHARING).await?;
    let changed = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(GUARD)
        .path(SHARING_PATH)
        .interface(SHARING)
        .member("Changed")
        .build()?;
    let mut signals = Signals::follow(bus, [changed, owner(GUARD)?]).await?;
    loop {
        board.set_shares(signals.during(shares(&sharing)).await);
        signals.changed().await?;
    }
}

async fn speech_pid(bus: &DBusProxy<'_>) -> Option<u32> {
    let name = BusName::try_from(SPEECH).expect("a valid name");
    bus.get_connection_unix_process_id(name).await.ok()
}

async fn follow_speech(bus: &Connection, board: &Board) -> zbus::Result<()> {
    let proxy = DBusProxy::new(bus).await?;
    let mut signals = Signals::follow(bus, [owner(SPEECH)?]).await?;
    loop {
        board.set_speech(signals.during(speech_pid(&proxy)).await);
        signals.changed().await?;
    }
}
