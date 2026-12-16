use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

const NAME: &str = "org.gnome.ScreenSaver";
const PATH: &str = "/org/gnome/ScreenSaver";

pub async fn follow(connection: &Connection, mut changed: impl FnMut(bool)) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .interface(NAME)
        .member("ActiveChanged")
        .build()?;
    let mut changes = MessageStream::for_match_rule(rule, connection, None).await?;
    let active = connection
        .call_method(Some(NAME), PATH, Some(NAME), "GetActive", &())
        .await
        .ok()
        .and_then(|reply| reply.body().deserialize::<bool>().ok())
        .unwrap_or(false);
    changed(active);
    while let Some(change) = changes.next().await {
        if let Ok(active) = change?.body().deserialize::<bool>() {
            changed(active);
        }
    }
    Ok(())
}

pub async fn lock(connection: &Connection) -> zbus::Result<()> {
    connection
        .call_method(Some(NAME), PATH, Some(NAME), "Lock", &())
        .await
        .map(drop)
}
