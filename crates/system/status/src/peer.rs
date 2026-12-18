use std::fs;
use std::os::fd::AsFd;
use std::path::Path;

use luft_identity::caller::{self, Caller};
use zbus::message::Header;
use zbus::names::{BusName, UniqueName};
use zbus::{Connection, fdo};

pub async fn runs(connection: &Connection, sender: &UniqueName<'_>, program: &Path) -> bool {
    let Ok(bus) = fdo::DBusProxy::new(connection).await else {
        return false;
    };
    let Ok(credentials) = bus
        .get_connection_credentials(BusName::from(sender.to_owned()))
        .await
    else {
        return false;
    };
    let Some(process) = credentials.process_fd() else {
        return false;
    };
    let pidfd = process.as_fd();
    if caller::sandboxed(pidfd) != Caller::You {
        return false;
    }
    let Some(pid) = caller::pid_of(pidfd) else {
        return false;
    };
    fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|running| running == program)
        && caller::pid_of(pidfd) == Some(pid)
}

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
