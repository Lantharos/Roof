use std::collections::HashMap;
use std::os::fd::{AsFd, OwnedFd};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_io::Async;
use futures_lite::future;
use luft_identity::caller::{self, Caller};
use serde_json::json;
use status::peer::refuse_sandboxed;
use zbus::fdo::ObjectManagerProxy;
use zbus::message::Header;
use zbus::{Connection, DBusError, OwnedFd as BusFd, OwnedVariant, interface};

use super::asking::{Asking, left_bus};
use super::focus::Focus;
use crate::screensaver::Shield;

pub(crate) const PATH: &str = "/com/lantharos/Roof/DriveAccess";
const SANDBOX: &str = "/usr/lib/luft/apps/com.lantharos.schelf/sandbox";
const UDISKS: &str = "org.freedesktop.UDisks2";
const UDISKS_PATH: &str = "/org/freedesktop/UDisks2";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const FILESYSTEM: &str = "org.freedesktop.UDisks2.Filesystem";
const JUST_USED: Duration = Duration::from_secs(10);
const WINDOW: Duration = Duration::from_secs(60);
const PER_WINDOW: usize = 3;

#[derive(DBusError, Debug)]
#[zbus(prefix = "com.lantharos.Roof.DriveAccess.Error")]
pub(crate) enum Refusal {
    #[zbus(error)]
    ZBus(zbus::Error),
    NotSchelf(String),
    NotSandboxed(String),
    Locked(String),
    NotInFront(String),
    Busy(String),
    TooMany(String),
    Unknown(String),
    Closed(String),
}

struct Drive {
    label: String,
    size: u64,
}

/// Asks whether a sandboxed app may use a drive it looked for. Only Schelf
/// from the system image asks, for the app whose process it hands over, and
/// only while that app is in front or was a moment ago. The prompt names the
/// app by its sandbox and the drive by what UDisks says of it.
pub(crate) struct DriveAccess {
    asking: Arc<Asking>,
    focus: Arc<Focus>,
    shield: Arc<Shield>,
    open: Mutex<bool>,
    asked: Mutex<HashMap<String, Vec<Instant>>>,
}

struct Turn<'a>(&'a Mutex<bool>);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        *self.0.lock().expect("never poisoned") = false;
    }
}

impl DriveAccess {
    pub(crate) fn new(asking: Arc<Asking>, focus: Arc<Focus>, shield: Arc<Shield>) -> Self {
        Self {
            asking,
            focus,
            shield,
            open: Mutex::default(),
            asked: Mutex::default(),
        }
    }

    fn too_many(&self, app: &str) -> bool {
        let mut asked = self.asked.lock().expect("never poisoned");
        let recent = asked.entry(app.to_owned()).or_default();
        recent.retain(|time| time.elapsed() < WINDOW);
        if recent.len() >= PER_WINDOW {
            return true;
        }
        recent.push(Instant::now());
        false
    }

    fn take_turn(&self) -> Option<Turn<'_>> {
        let mut open = self.open.lock().expect("never poisoned");
        if *open {
            return None;
        }
        *open = true;
        Some(Turn(&self.open))
    }

    async fn confirm(
        &self,
        connection: &Connection,
        sender: &str,
        app: &str,
        process: OwnedFd,
        drive: Drive,
    ) -> Result<bool, Refusal> {
        let asked =
            json!({ "kind": "drive", "appId": app, "label": drive.label, "size": drive.size });
        let exited = async {
            if let Ok(process) = Async::new(process) {
                let _ = process.readable().await;
            }
        };
        let gone = future::or(left_bus(connection, sender), exited);
        let said = self.asking.show_until(&asked, gone).await;
        match said.map_err(zbus::Error::from)? {
            Some(said) => Ok(said["allow"] == true),
            None => Err(Refusal::Closed(
                "The prompt closed without an answer".into(),
            )),
        }
    }
}

async fn mounted(uuid: &str) -> zbus::Result<Option<Drive>> {
    let system = Connection::system().await?;
    let objects = ObjectManagerProxy::builder(&system)
        .destination(UDISKS)
        .path(UDISKS_PATH)
        .build()
        .await?
        .get_managed_objects()
        .await?;
    let text =
        |value: Option<&OwnedVariant>| value.and_then(|value| String::try_from(value.clone()).ok());
    let found: Vec<Drive> = objects
        .values()
        .filter_map(|interfaces| {
            let block = interfaces.get(BLOCK)?;
            let mount_points = interfaces.get(FILESYSTEM)?.get("MountPoints")?;
            let mounted = <Vec<Vec<u8>>>::try_from(mount_points.clone())
                .is_ok_and(|points| !points.is_empty());
            (mounted && text(block.get("IdUUID")).as_deref() == Some(uuid)).then(|| Drive {
                label: text(block.get("IdLabel")).unwrap_or_default(),
                size: block
                    .get("Size")
                    .and_then(|size| u64::try_from(size.clone()).ok())
                    .unwrap_or(0),
            })
        })
        .collect();
    Ok(match <[Drive; 1]>::try_from(found) {
        Ok([drive]) => Some(drive),
        Err(_) => None,
    })
}

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "com.lantharos.Roof.DriveAccess")]
impl DriveAccess {
    async fn ask(
        &self,
        app: BusFd,
        drive: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<bool, Refusal> {
        refuse_sandboxed(&header, connection, "Sandboxed apps can't ask for drives")
            .await
            .map_err(zbus::Error::from)?;
        if caller::luft_program(connection, &header, &[SANDBOX])
            .await
            .is_none()
        {
            return Err(Refusal::NotSchelf(
                "Only Schelf from the system image can ask whether an app may use a drive".into(),
            ));
        }
        let process = OwnedFd::from(app);
        let Caller::App(app) = caller::sandboxed(process.as_fd()) else {
            return Err(Refusal::NotSandboxed(
                "The process handed over isn't in a sandbox".into(),
            ));
        };
        if self.shield.locked() {
            return Err(Refusal::Locked("The screen is locked".into()));
        }
        if !self.focus.lately_shows(&app, JUST_USED) {
            return Err(Refusal::NotInFront(
                "Only the app in front, or one used a moment ago, can be asked about".into(),
            ));
        }
        let busy = || Refusal::Busy("Another drive is being asked about".into());
        if *self.open.lock().expect("never poisoned") {
            return Err(busy());
        }
        if self.too_many(&app) {
            return Err(Refusal::TooMany(
                "This app was asked about drives too often in the last minute".into(),
            ));
        }
        let Some(found) = mounted(&drive).await? else {
            return Err(Refusal::Unknown("That drive isn't mounted".into()));
        };
        let Some(_turn) = self.take_turn() else {
            return Err(busy());
        };
        let sender = header.sender().map(ToString::to_string).unwrap_or_default();
        self.confirm(connection, &sender, &app, process, found)
            .await
    }
}
