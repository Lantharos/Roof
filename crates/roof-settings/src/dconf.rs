use std::collections::HashMap;

use zbus::Connection;
use zgvariant::serialized::Context;
use zgvariant::{Endian, Variant, to_bytes};

const RECENT_SOURCES: &str = "/org/gnome/desktop/input-sources/mru-sources";

pub type Changes = HashMap<String, Option<Variant<'static>>>;

pub async fn change(connection: &Connection, changes: &Changes) -> zbus::Result<()> {
    let bytes = to_bytes(Context::new(Endian::Little, 0), changes)
        .map_err(|error| zbus::Error::Failure(error.to_string()))?;
    connection
        .call_method(
            Some("ca.desrt.dconf"),
            "/ca/desrt/dconf/Writer/user",
            Some("ca.desrt.dconf.Writer"),
            "Change",
            &(bytes.bytes()),
        )
        .await?;
    Ok(())
}

pub async fn remember_sources(
    connection: &Connection,
    recent: &[(String, String)],
) -> zbus::Result<()> {
    let sources: Vec<(String, String)> = recent.to_vec();
    let changes = HashMap::from([(RECENT_SOURCES.to_owned(), Some(Variant::from(sources)))]);
    change(connection, &changes).await
}
