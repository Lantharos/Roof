use std::fs;
use std::os::fd::{AsFd, AsRawFd};
use std::path::Path;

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
    let Some(pid) = pid_of(process) else {
        return false;
    };
    fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|running| running == program)
        && pid_of(process) == Some(pid)
}

fn pid_of(process: &impl AsFd) -> Option<i32> {
    let info =
        fs::read_to_string(format!("/proc/self/fdinfo/{}", process.as_fd().as_raw_fd())).ok()?;
    info.lines()
        .find_map(|line| line.strip_prefix("Pid:"))?
        .trim()
        .parse()
        .ok()
        .filter(|&pid| pid > 0)
}

pub async fn refuse_sandboxed(
    header: &Header<'_>,
    connection: &Connection,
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
