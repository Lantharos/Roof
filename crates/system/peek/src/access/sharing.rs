use std::sync::Arc;

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use super::Level;
use super::grants::WindowAccess;
use crate::tasks;

const ROOF: &str = "com.lantharos.Roof";
const PATH: &str = "/com/lantharos/Roof/Sharing";
const SHARING: &str = "com.lantharos.Roof.Sharing";

fn kind(level: Level) -> &'static str {
    match level {
        Level::See => "windows-see",
        Level::Use => "windows-use",
    }
}

/// Lists a program's access to windows with what is shared now, so the
/// person can see and revoke it.
pub(crate) async fn begin(connection: &Connection, unit: &str, level: Level) -> Option<String> {
    let begun = connection
        .call_method(
            Some(ROOF),
            PATH,
            Some(SHARING),
            "Begin",
            &(unit, kind(level), ""),
        )
        .await
        .and_then(|reply| reply.body().deserialize::<String>());
    begun
        .inspect_err(|error| {
            eprintln!("peek: the access isn't listed with what is shared: {error}")
        })
        .ok()
}

pub(crate) fn end(connection: &Connection, shared: String) {
    let ending = connection.clone();
    tasks::spawn(async move {
        let _ = ending
            .call_method(Some(ROOF), PATH, Some(SHARING), "End", &shared)
            .await;
    })
    .detach();
}

/// Revokes access the person stopped sharing.
pub(crate) async fn follow_revoked(
    connection: Connection,
    access: Arc<WindowAccess>,
) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(ROOF)
        .interface(SHARING)
        .member("Revoked")
        .path(PATH)
        .build()?;
    let mut revoked = MessageStream::for_match_rule(rule, &connection, None).await?;
    while let Some(message) = revoked.next().await {
        if let Ok(shared) = message?.body().deserialize::<String>() {
            access.revoke_shared(&shared, &connection);
        }
    }
    Ok(())
}
