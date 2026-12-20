use std::sync::Arc;

use futures_lite::StreamExt;
use zbus::{Connection, Proxy};

use super::Level;
use super::grants::WindowAccess;
use crate::tasks;

const ROOF: &str = "com.lantharos.Roof";
const PATH: &str = "/com/lantharos/Roof/Sharing";
const SHARING: &str = "com.lantharos.Roof.Sharing";

fn kind(level: Level) -> &'static str {
    match level {
        Level::Private => "windows-private",
        Level::See => "windows-see",
        Level::Use => "windows-use",
    }
}

/// Lists a program's access to windows with what is shared now, so the
/// person can see and revoke it.
pub(crate) async fn begin(
    connection: &Connection,
    app: &str,
    level: Level,
    grant: &str,
) -> zbus::Result<String> {
    connection
        .call_method(
            Some(ROOF),
            PATH,
            Some(SHARING),
            "Begin",
            &(app, kind(level), grant),
        )
        .await?
        .body()
        .deserialize()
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
    let proxy = Proxy::new(&connection, ROOF, PATH, SHARING).await?;
    let mut revoked = proxy.receive_signal("Revoked").await?;
    let mut owners = proxy.receive_owner_changed().await?;
    futures_lite::future::or(
        async {
            while let Some(message) = revoked.next().await {
                let shared = message.body().deserialize::<String>()?;
                access.revoke_shared(&shared, &connection);
            }
            Ok(())
        },
        async {
            while owners.next().await.is_some() {
                access.revoke_all(&connection);
            }
            Ok(())
        },
    )
    .await
}
