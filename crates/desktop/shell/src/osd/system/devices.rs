use settings::Snapshot;
use std::collections::HashMap;
use zbus::{Connection, OwnedObjectPath, OwnedVariant};

use super::{store, uncached};
use crate::osd::notice::{Notice, Osd};

const SENSORS: &str = "net.hadess.SensorProxy";
const SENSORS_PATH: &str = "/net/hadess/SensorProxy";
const ORIENTATION_LOCK: &str = "/com/lantharos/luft/touchscreen/orientation-lock";
const UPOWER: &str = "org.freedesktop.UPower";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE: &str = "org.freedesktop.UPower.Device";
const BATTERY_KINDS: [u32; 2] = [2, 3];
const UDISKS: &str = "org.freedesktop.UDisks2";
const UDISKS_PATH: &str = "/org/freedesktop/UDisks2";
const DRIVE: &str = "org.freedesktop.UDisks2.Drive";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const FILESYSTEM: &str = "org.freedesktop.UDisks2.Filesystem";

type Interfaces = HashMap<String, HashMap<String, OwnedVariant>>;

pub(super) async fn rotation_lock(session: &Connection, system: &Connection, osd: &Osd) {
    let present = match uncached(system, SENSORS, SENSORS_PATH, SENSORS).await {
        Ok(sensors) => sensors
            .get_property::<bool>("HasAccelerometer")
            .await
            .unwrap_or(false),
        Err(_) => false,
    };
    if !present {
        return;
    }
    let locked = !Snapshot::current().flag(ORIENTATION_LOCK, false);
    store(session, ORIENTATION_LOCK, Some(locked.into())).await;
    osd.show(Notice::icon(if locked {
        "rotation-locked"
    } else {
        "rotation-allowed"
    }));
}

pub(super) async fn battery(system: &Connection, osd: &Osd) {
    let Ok(device) = uncached(system, UPOWER, DISPLAY, DEVICE).await else {
        return;
    };
    let kind: u32 = device.get_property("Type").await.unwrap_or(0);
    if !BATTERY_KINDS.contains(&kind) {
        return;
    }
    let icon: String = device.get_property("IconName").await.unwrap_or_default();
    let percentage: f64 = device.get_property("Percentage").await.unwrap_or(0.0);
    let icon = icon.strip_suffix("-symbolic").unwrap_or(&icon).to_owned();
    osd.show(Notice::level(icon, percentage / 100.0, 1.0));
}

pub(super) async fn eject(osd: &Osd) {
    osd.show(Notice::icon("media-eject"));
    if let Err(error) = eject_drive().await {
        eprintln!("shell: the drive didn't eject: {error}");
    }
}

async fn eject_drive() -> zbus::Result<()> {
    let system = &Connection::system().await?;
    let objects: HashMap<OwnedObjectPath, Interfaces> = uncached(
        system,
        UDISKS,
        UDISKS_PATH,
        "org.freedesktop.DBus.ObjectManager",
    )
    .await?
    .call("GetManagedObjects", &())
    .await?;
    let flag = |interfaces: &Interfaces, name: &str| {
        interfaces
            .get(DRIVE)
            .and_then(|drive| bool::try_from(drive.get(name)?).ok())
            .unwrap_or(false)
    };
    let ejectable: Vec<(&OwnedObjectPath, &Interfaces)> = objects
        .iter()
        .filter(|(_, interfaces)| flag(interfaces, "Ejectable"))
        .collect();
    let Some((drive, _)) = ejectable
        .iter()
        .find(|(_, interfaces)| flag(interfaces, "MediaAvailable"))
        .or(ejectable.first())
    else {
        return Ok(());
    };
    for (path, interfaces) in &objects {
        let on_drive = interfaces
            .get(BLOCK)
            .and_then(|block| OwnedObjectPath::try_from(block.get("Drive")?.try_clone().ok()?).ok())
            .is_some_and(|owner| owner == **drive);
        if on_drive && interfaces.contains_key(FILESYSTEM) {
            let _ = uncached(system, UDISKS, path.as_str(), FILESYSTEM)
                .await?
                .call::<_, _, ()>("Unmount", &(HashMap::<&str, OwnedVariant>::new(),))
                .await;
        }
    }
    uncached(system, UDISKS, drive.as_str(), DRIVE)
        .await?
        .call::<_, _, ()>("Eject", &(HashMap::<&str, OwnedVariant>::new(),))
        .await
}
