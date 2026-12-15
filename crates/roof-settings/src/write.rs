use std::collections::HashMap;

use zbus::Connection;
use zgvariant::serialized::Context;
use zgvariant::{Endian, Variant, to_bytes};

pub async fn write(
    connection: &Connection,
    changes: HashMap<&str, Option<Variant<'_>>>,
) -> zbus::Result<()> {
    let bytes = to_bytes(Context::new(Endian::Little, 0), &changes)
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
