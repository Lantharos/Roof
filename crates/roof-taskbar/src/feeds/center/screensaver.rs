use zbus::Connection;

use roof_status::{Notifier, screensaver};

pub(super) async fn follow(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    screensaver::follow(&connection, |active| {
        notifier.publish("locked", active.to_string())
    })
    .await
}
