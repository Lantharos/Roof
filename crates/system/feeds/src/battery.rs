use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use adler::{Feed, Update};
use serde_json::json;
use status::bus::Signals;
use std::collections::{BTreeMap, HashMap};
use zbus::{Connection, MatchRule, OwnedObjectPath, OwnedVariant, message::Type};

use crate::Notifier;

const UPOWER: &str = "org.freedesktop.UPower";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE: &str = "org.freedesktop.UPower.Device";
const CHARGING: u32 = 1;
const DISCHARGING: u32 = 2;
const FULL: u32 = 4;
const LINE_POWER: u32 = 1;

pub struct BatteryFeed {
    notifier: Notifier,
    woken: OwnedFd,
}

impl BatteryFeed {
    pub fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        crate::bus::watch("battery", notifier.clone(), watch);
        Ok(Self { notifier, woken })
    }
}

impl Feed for BatteryFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }
}

#[derive(Default)]
struct DisplayState {
    present: bool,
    percent: f64,
    state: u32,
    time_to_full: i64,
    time_to_empty: i64,
}

impl DisplayState {
    fn apply(&mut self, map: &mut HashMap<String, OwnedVariant>) {
        if let Some(value) = map.remove("IsPresent").and_then(|v| bool::try_from(v).ok()) {
            self.present = value;
        }
        if let Some(value) = map.remove("Percentage").and_then(|v| f64::try_from(v).ok()) {
            self.percent = value;
        }
        if let Some(value) = map.remove("State").and_then(|v| u32::try_from(v).ok()) {
            self.state = value;
        }
        if let Some(value) = map.remove("TimeToFull").and_then(|v| i64::try_from(v).ok()) {
            self.time_to_full = value;
        }
        if let Some(value) = map
            .remove("TimeToEmpty")
            .and_then(|v| i64::try_from(v).ok())
        {
            self.time_to_empty = value;
        }
    }

    fn state(&self, chargers: &BTreeMap<String, bool>) -> u32 {
        if chargers.is_empty() {
            return self.state;
        }
        match chargers.values().any(|&online| online) {
            true if self.state == DISCHARGING => CHARGING,
            true => self.state,
            false => DISCHARGING,
        }
    }

    fn json(&self, devices: &Devices) -> serde_json::Value {
        let state = self.state(&devices.chargers);
        let seconds = if state != self.state {
            0
        } else if state == CHARGING {
            self.time_to_full
        } else {
            self.time_to_empty
        };
        let peripherals: Vec<serde_json::Value> = devices
            .accessories
            .iter()
            .map(|(path, accessory)| accessory.json(path))
            .collect();
        json!({
            "present": self.present,
            "percent": self.percent.round(),
            "charging": state == CHARGING || state == FULL,
            "state": state,
            "seconds": seconds,
            "peripherals": peripherals,
        })
    }
}

#[derive(Default)]
struct Devices {
    accessories: BTreeMap<String, AccessoryState>,
    chargers: BTreeMap<String, bool>,
}

impl Devices {
    async fn read_all(&mut self, connection: &Connection) -> zbus::Result<()> {
        let Ok(list) = connection
            .call_method(
                Some(UPOWER),
                "/org/freedesktop/UPower",
                Some(UPOWER),
                "EnumerateDevices",
                &(),
            )
            .await
        else {
            return Ok(());
        };
        for path in list.body().deserialize::<Vec<OwnedObjectPath>>()? {
            self.read(connection, path.as_str()).await;
        }
        Ok(())
    }

    async fn read(&mut self, connection: &Connection, path: &str) {
        let mut map = properties(connection, path).await;
        self.remove(path);
        if map.get("Type").and_then(|kind| u32::try_from(kind).ok()) == Some(LINE_POWER) {
            self.chargers.insert(path.into(), take(&mut map, "Online"));
        } else if let Some(accessory) = AccessoryState::from_map(&mut map) {
            self.accessories.insert(path.into(), accessory);
        }
    }

    fn remove(&mut self, path: &str) {
        self.accessories.remove(path);
        self.chargers.remove(path);
    }

    fn apply(&mut self, path: &str, changed: &mut HashMap<String, OwnedVariant>) -> bool {
        if let Some(online) = self.chargers.get_mut(path) {
            if changed.contains_key("Online") {
                *online = take(changed, "Online");
            }
        } else if let Some(accessory) = self.accessories.get_mut(path) {
            if !accessory.apply(changed) {
                self.accessories.remove(path);
            }
        } else {
            return false;
        }
        true
    }
}

struct AccessoryState {
    name: String,
    kind: u32,
    percent: f64,
    state: u32,
}

impl AccessoryState {
    fn from_map(map: &mut HashMap<String, OwnedVariant>) -> Option<Self> {
        if take::<bool>(map, "IsPresent")
            && !take::<bool>(map, "PowerSupply")
            && map.contains_key("Percentage")
        {
            Some(Self {
                name: take::<String>(map, "Model"),
                kind: take::<u32>(map, "Type"),
                percent: take::<f64>(map, "Percentage"),
                state: take::<u32>(map, "State"),
            })
        } else {
            None
        }
    }

    fn apply(&mut self, map: &mut HashMap<String, OwnedVariant>) -> bool {
        if let Some(present) = map.remove("IsPresent").and_then(|v| bool::try_from(v).ok())
            && !present
        {
            return false;
        }
        if let Some(supply) = map
            .remove("PowerSupply")
            .and_then(|v| bool::try_from(v).ok())
            && supply
        {
            return false;
        }
        if let Some(name) = map.remove("Model").and_then(|v| String::try_from(v).ok()) {
            self.name = name;
        }
        if let Some(kind) = map.remove("Type").and_then(|v| u32::try_from(v).ok()) {
            self.kind = kind;
        }
        if let Some(percent) = map.remove("Percentage").and_then(|v| f64::try_from(v).ok()) {
            self.percent = percent;
        }
        if let Some(state) = map.remove("State").and_then(|v| u32::try_from(v).ok()) {
            self.state = state;
        }
        true
    }

    fn json(&self, path: &str) -> serde_json::Value {
        json!({
            "id": path,
            "name": self.name,
            "kind": self.kind,
            "percent": self.percent.round(),
            "state": self.state,
        })
    }
}

pub async fn watch(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(UPOWER)
        .path_namespace("/org/freedesktop/UPower")
        .build()?;
    let signals = Signals::follow(&connection, [rule]).await?;
    let mut devices = Devices::default();
    let mut display = DisplayState::default();
    display.apply(&mut properties(&connection, DISPLAY).await);
    devices.read_all(&connection).await?;
    let mut previous = display.json(&devices).to_string();
    notifier.publish("battery", previous.clone());
    loop {
        let message = signals.next().await?;
        let header = message.header();
        match header.member().map(|m| m.as_str()) {
            Some("DeviceAdded") => {
                let path = message.body().deserialize::<OwnedObjectPath>()?;
                devices.read(&connection, path.as_str()).await;
            }
            Some("DeviceRemoved") => {
                let path = message.body().deserialize::<OwnedObjectPath>()?;
                devices.remove(path.as_str());
            }
            Some("PropertiesChanged") => {
                let Some(path) = header.path().map(|p| p.as_str()) else {
                    continue;
                };
                let (interface, mut changed, invalidated) =
                    message
                        .body()
                        .deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>()?;
                if interface != DEVICE {
                    continue;
                }
                let relevant = |key: &str| {
                    matches!(
                        key,
                        "IsPresent"
                            | "Online"
                            | "PowerSupply"
                            | "State"
                            | "TimeToEmpty"
                            | "TimeToFull"
                            | "Percentage"
                            | "Type"
                            | "Model"
                    )
                };
                if !changed
                    .keys()
                    .chain(&invalidated)
                    .any(|key| relevant(key.as_str()))
                {
                    continue;
                }
                let needs_refresh = invalidated.iter().any(|key| relevant(key.as_str()));
                if path == DISPLAY {
                    if needs_refresh {
                        display = DisplayState::default();
                        display.apply(&mut properties(&connection, path).await);
                    } else {
                        display.apply(&mut changed);
                    }
                } else if path.starts_with("/org/freedesktop/UPower/devices/")
                    && (needs_refresh || !devices.apply(path, &mut changed))
                {
                    devices.read(&connection, path).await;
                }
            }
            _ => continue,
        }
        let next = display.json(&devices).to_string();
        if next != previous {
            previous = next;
            notifier.publish("battery", previous.clone());
        }
    }
}

async fn properties(connection: &Connection, path: &str) -> HashMap<String, OwnedVariant> {
    let Ok(reply) = connection
        .call_method(
            Some(UPOWER),
            path,
            Some("org.freedesktop.DBus.Properties"),
            "GetAll",
            &(DEVICE,),
        )
        .await
    else {
        return HashMap::new();
    };
    reply.body().deserialize().unwrap_or_default()
}

fn take<T: TryFrom<OwnedVariant> + Default>(
    map: &mut HashMap<String, OwnedVariant>,
    key: &str,
) -> T {
    map.remove(key)
        .and_then(|v| v.try_into().ok())
        .unwrap_or_default()
}
