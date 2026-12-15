use std::fs;
use std::os::fd::{AsFd, AsRawFd};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use zbus::message::Header;
use zbus::names::BusName;
use zbus::{Connection, fdo, interface};

use super::Command;
use super::store::Store;

pub(super) const LOCK_PATH: &str = "/com/lantharos/Roof/LockScreen";
pub(super) const LOCK_INTERFACE: &str = "com.lantharos.Roof.LockScreen";

#[derive(Clone)]
pub(super) struct LockScreen {
    pub(super) store: Arc<Mutex<Store>>,
    pub(super) media: Arc<Mutex<String>>,
    pub(super) commands: Sender<Command>,
    pub(super) locker: PathBuf,
}

#[interface(name = "com.lantharos.Roof.LockScreen")]
impl LockScreen {
    async fn summary(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<(String, String)> {
        self.admit(&header, connection).await?;
        let notices = self.store.lock().expect("never poisoned").unseen_json();
        let media = self.media.lock().expect("never poisoned").clone();
        Ok((notices, media))
    }

    async fn control(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        action: String,
    ) -> fdo::Result<()> {
        self.admit(&header, connection).await?;
        let method = match action.as_str() {
            "previous" => "Previous",
            "toggle" => "PlayPause",
            "next" => "Next",
            _ => return Err(fdo::Error::InvalidArgs(action)),
        };
        let media = self.media.lock().expect("never poisoned").clone();
        let player: Value = serde_json::from_str(&media).unwrap_or_default();
        if let Some(bus) = player["bus"].as_str() {
            let _ = self.commands.send(Command::Media(bus.to_owned(), method));
        }
        Ok(())
    }
}

impl LockScreen {
    async fn admit(&self, header: &Header<'_>, connection: &Connection) -> fdo::Result<()> {
        let refused = || fdo::Error::AccessDenied("only the lock screen may ask".into());
        let sender = header.sender().ok_or_else(refused)?;
        let credentials = fdo::DBusProxy::new(connection)
            .await?
            .get_connection_credentials(BusName::from(sender.to_owned()))
            .await?;
        let process = credentials.process_fd().ok_or_else(refused)?;
        let pid = pid_of(process).ok_or_else(refused)?;
        let program = fs::read_link(format!("/proc/{pid}/exe")).map_err(|_| refused())?;
        if program == self.locker && pid_of(process) == Some(pid) {
            Ok(())
        } else {
            Err(refused())
        }
    }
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
