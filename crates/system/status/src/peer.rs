use luft_identity::caller::{self, Caller};
use zbus::message::Header;
use zbus::{Connection, fdo};

pub async fn refuse_sandboxed(
    header: &Header<'_>,
    connection: &Connection,
    refusal: &str,
) -> fdo::Result<()> {
    match caller::of_sender(connection, header).await {
        Caller::You => Ok(()),
        Caller::App(_) | Caller::Unknown => Err(fdo::Error::AccessDenied(refusal.into())),
    }
}
