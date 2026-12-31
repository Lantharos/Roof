use super::{Extensions, rows};
use serde_json::{Value, json};
use std::collections::HashMap;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, OwnedVariant, fdo, interface};

pub const PATH: &str = "/com/lantharos/Roof/FileActions";
const ROVER: &str = "/usr/lib/luft/apps/com.lantharos.rover/rover";
pub struct FileActions(pub Extensions);

impl FileActions {
    async fn call(
        &self,
        connection: &Connection,
        header: &Header<'_>,
        method: &str,
        args: Value,
    ) -> fdo::Result<Value> {
        luft_identity::caller::luft_program(connection, header, &[ROVER])
            .await
            .ok_or_else(|| {
                fdo::Error::AccessDenied(i18n::t!(crate::L10N, "extension-rover-only"))
            })?;
        self.0
            .ask(connection, header, "use file actions", method, args)
            .await
    }
}

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "com.lantharos.Roof.FileActions")]
impl FileActions {
    async fn list(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<Vec<HashMap<String, OwnedVariant>>> {
        rows(
            &self
                .call(connection, &header, "listFiles", json!([]))
                .await?,
        )
    }

    async fn opened(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
    ) -> fdo::Result<()> {
        self.call(connection, &header, "openedFile", json!([id]))
            .await?;
        Ok(())
    }

    async fn activate(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        id: String,
        choice: String,
        paths: Vec<String>,
    ) -> fdo::Result<()> {
        self.call(
            connection,
            &header,
            "activateFile",
            json!([id, choice, paths]),
        )
        .await?;
        Ok(())
    }

    #[zbus(signal)]
    pub async fn changed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}
