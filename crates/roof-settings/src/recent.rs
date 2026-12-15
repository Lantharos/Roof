use std::collections::HashMap;

use zbus::Connection;
use zgvariant::Variant;

use crate::write;

const RECENT_SOURCES: &str = "/org/gnome/desktop/input-sources/mru-sources";

pub async fn remember_sources(
    connection: &Connection,
    recent: &[(String, String)],
) -> zbus::Result<()> {
    let sources: Vec<(&str, &str)> = recent
        .iter()
        .map(|(kind, id)| (kind.as_str(), id.as_str()))
        .collect();
    write(
        connection,
        HashMap::from([(RECENT_SOURCES, Some(Variant::from(sources)))]),
    )
    .await
}
