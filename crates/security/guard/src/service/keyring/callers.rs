use std::os::fd::AsFd;
use std::path::Path;

use luft_shelter::Process;
use zbus::Connection;
use zbus::fdo::{self, DBusProxy};
use zbus::message::Header;
use zbus::names::BusName;

const SECRET_SERVICE: &str = "org.freedesktop.secrets";
const KEYRING: &str = "/usr/libexec/luft-keyring";
const PINENTRY: &str = "/usr/libexec/luft-pinentry";

/// Lets only Luft Keyring through: the owner of the secret service's name,
/// which outside development builds also has to have started sheltered
/// from the keyring's own program, so nothing watches what it's handed.
pub(super) async fn refuse_all_but_keyring(
    header: &Header<'_>,
    connection: &Connection,
) -> fdo::Result<()> {
    let refused = || fdo::Error::AccessDenied("Only the keyring can ask for passwords".into());
    let sender = header.sender().ok_or_else(refused)?;
    let bus = DBusProxy::new(connection).await?;
    let owner = bus
        .get_name_owner(BusName::try_from(SECRET_SERVICE)?)
        .await
        .map_err(|_| refused())?;
    if owner.as_str() != sender.as_str() {
        return Err(refused());
    }
    if cfg!(debug_assertions) {
        return Ok(());
    }
    let credentials = bus
        .get_connection_credentials(BusName::Unique(sender.to_owned()))
        .await?;
    let user = credentials.unix_user_id().ok_or_else(refused)?;
    let pidfd = credentials.process_fd().ok_or_else(refused)?;
    Process::pinned(pidfd.as_fd())
        .and_then(|process| process.started_sheltered(Path::new(KEYRING), user))
        .map_err(|_| refused())
}

/// Lets only luft-pinentry through, outside development builds, which test
/// against a stand-in.
pub(super) async fn refuse_all_but_pinentry(
    header: &Header<'_>,
    connection: &Connection,
) -> fdo::Result<()> {
    if cfg!(debug_assertions)
        || luft_identity::caller::luft_program(connection, header, &[PINENTRY])
            .await
            .is_some()
    {
        Ok(())
    } else {
        Err(fdo::Error::AccessDenied(
            "Only luft-pinentry can ask for passphrases".into(),
        ))
    }
}
