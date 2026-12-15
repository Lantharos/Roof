use std::path::Path;

use zbus::fdo;
use zbus::message::Header;

pub(crate) async fn refuse_sandboxed(
    header: &Header<'_>,
    connection: &zbus::Connection,
    refusal: &str,
) -> fdo::Result<()> {
    let sender = header
        .sender()
        .ok_or_else(|| fdo::Error::AccessDenied("The caller is unknown".into()))?;
    let caller = fdo::DBusProxy::new(connection)
        .await?
        .get_connection_unix_process_id(sender.clone().into())
        .await?;
    if Path::new(&format!("/proc/{caller}/root/.flatpak-info")).exists() {
        return Err(fdo::Error::AccessDenied(refusal.into()));
    }
    Ok(())
}
