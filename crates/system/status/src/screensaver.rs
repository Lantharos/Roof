use zbus::message::Type;
use zbus::{Connection, MatchRule};

use crate::bus::Signals;

const NAME: &str = "org.gnome.ScreenSaver";
const PATH: &str = "/org/gnome/ScreenSaver";

pub async fn follow(connection: &Connection, mut changed: impl FnMut(bool)) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .interface(NAME)
        .member("ActiveChanged")
        .build()?;
    let changes = Signals::follow(connection, [rule]).await?;
    let active = connection
        .call_method(Some(NAME), PATH, Some(NAME), "GetActive", &())
        .await
        .ok()
        .and_then(|reply| reply.body().deserialize::<bool>().ok())
        .unwrap_or(false);
    changed(active);
    loop {
        if let Ok(active) = changes.next().await?.body().deserialize::<bool>() {
            changed(active);
        }
    }
}

pub async fn lock(connection: &Connection) -> zbus::Result<()> {
    connection
        .call_method(Some(NAME), PATH, Some(NAME), "Lock", &())
        .await
        .map(drop)
}
