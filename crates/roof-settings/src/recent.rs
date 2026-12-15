use std::collections::HashMap;

use zbus::Connection;
use zgvariant::serialized::Context;
use zgvariant::{Endian, Variant, to_bytes};

const RECENT_SOURCES: &str = "/org/gnome/desktop/input-sources/mru-sources";

pub async fn remember_sources(
    connection: &Connection,
    recent: &[(String, String)],
) -> zbus::Result<()> {
    let sources: Vec<(&str, &str)> = recent
        .iter()
        .map(|(kind, id)| (kind.as_str(), id.as_str()))
        .collect();
    let change = HashMap::from([(RECENT_SOURCES, Some(Variant::from(sources)))]);
    let bytes = to_bytes(Context::new(Endian::Little, 0), &change)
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
