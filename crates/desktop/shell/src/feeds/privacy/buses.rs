use std::collections::HashMap;
use std::pin::pin;
use std::thread;

use futures_lite::{StreamExt, future};
use zbus::fdo::DBusProxy;
use zbus::names::BusName;
use zbus::{Connection, OwnedVariant, Proxy};

use super::board::{Board, Share};

const GUARD: &str = "com.lantharos.Roof";
const SHARING_PATH: &str = "/com/lantharos/Roof/Sharing";
const SHARING: &str = "com.lantharos.Roof.Sharing";
const SPEECH: &str = "com.lantharos.Speech1";

/// Follows what apps share through Roof's guard, and which process records
/// for dictation, on a thread of their own.
pub(super) fn follow(bus: Connection, board: Board) {
    thread::Builder::new()
        .name("roof-privacy-buses".into())
        .spawn(move || {
            let followed = zbus::block_on(future::zip(
                follow_sharing(&bus, &board),
                follow_speech(&bus, &board),
            ));
            for error in [followed.0.err(), followed.1.err()].into_iter().flatten() {
                eprintln!("shell: the privacy indicator lost a source: {error}");
            }
        })
        .expect("threads start");
}

pub(super) fn stop_share(bus: &Connection, id: String) {
    let bus = bus.clone();
    thread::spawn(move || {
        let stopped = zbus::block_on(bus.call_method(
            Some(GUARD),
            SHARING_PATH,
            Some(SHARING),
            "Revoke",
            &(id.as_str(),),
        ));
        if let Err(error) = stopped {
            eprintln!("shell: sharing {id} didn't stop: {error}");
        }
    });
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
    let mut changes = pin!(sharing.receive_signal("Changed").await?);
    let mut owners = pin!(sharing.receive_owner_changed().await?);
    loop {
        board.set_shares(shares(&sharing).await);
        let next = future::or(async { changes.next().await.map(|_| ()) }, async {
            owners.next().await.map(|_| ())
        });
        if next.await.is_none() {
            return Ok(());
        }
    }
}

async fn speech_pid(bus: &DBusProxy<'_>) -> Option<u32> {
    let name = BusName::try_from(SPEECH).expect("a valid name");
    bus.get_connection_unix_process_id(name).await.ok()
}

async fn follow_speech(bus: &Connection, board: &Board) -> zbus::Result<()> {
    let proxy = DBusProxy::new(bus).await?;
    let mut owners = pin!(
        proxy
            .receive_name_owner_changed_with_args(&[(0, SPEECH)])
            .await?
    );
    board.set_speech(speech_pid(&proxy).await);
    while owners.next().await.is_some() {
        board.set_speech(speech_pid(&proxy).await);
    }
    Ok(())
}
