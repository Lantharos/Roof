use i18n::t;
use zbus::{Connection, OwnedVariant};

use crate::L10N;
use crate::errors::{Answer, TandemError};

const SCREENSAVER: &str = "org.gnome.ScreenSaver";
const SCREENSAVER_PATH: &str = "/org/gnome/ScreenSaver";
const ROOF: &str = "com.lantharos.Roof";
const DIALOGS_PATH: &str = "/com/lantharos/Roof/Dialogs";
const DIALOGS: &str = "com.lantharos.Roof.Dialogs";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The screen tandem acts on: a hidden display nobody sits at, or the
/// person's own desktop, which is off limits while it is locked or a
/// system prompt is open on it.
#[derive(Clone, Copy)]
pub(crate) enum Screen {
    Hidden,
    Desktop,
}

async fn locked(connection: &Connection) -> zbus::Result<bool> {
    connection
        .call_method(
            Some(SCREENSAVER),
            SCREENSAVER_PATH,
            Some(SCREENSAVER),
            "GetActive",
            &(),
        )
        .await?
        .body()
        .deserialize()
}

pub(crate) async fn property(
    connection: &Connection,
    destination: &str,
    path: &str,
    interface: &str,
    name: &str,
) -> zbus::Result<bool> {
    let value: OwnedVariant = connection
        .call_method(
            Some(destination),
            path,
            Some(PROPERTIES),
            "Get",
            &(interface, name),
        )
        .await?
        .body()
        .deserialize()?;
    bool::try_from(value)
}

impl Screen {
    pub(crate) async fn require_open(self, connection: &Connection) -> Answer<()> {
        let Self::Desktop = self else {
            return Ok(());
        };
        let guarded = locked(connection).await.unwrap_or(true)
            || property(connection, ROOF, DIALOGS_PATH, DIALOGS, "Prompting")
                .await
                .unwrap_or(true);
        if guarded {
            return Err(TandemError::Busy(t!(L10N, "tandem-error-screen-busy")));
        }
        Ok(())
    }
}
