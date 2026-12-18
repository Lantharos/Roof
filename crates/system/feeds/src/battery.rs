use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use adler::{Feed, Update};
use futures_lite::StreamExt;
use serde_json::json;
use std::collections::{BTreeMap, HashMap};
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath, OwnedVariant, message::Type};

use crate::Notifier;

const UPOWER: &str = "org.freedesktop.UPower";
const DISPLAY: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE: &str = "org.freedesktop.UPower.Device";
const CHARGING: u32 = 1;
const FULL: u32 = 4;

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

pub async fn watch(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(UPOWER)
        .path_namespace("/org/freedesktop/UPower")
        .build()?;
    let mut stream = MessageStream::for_match_rule(rule, &connection, None).await?;
    let mut devices = BTreeMap::new();
    let mut display = snapshot(&connection, DISPLAY).await;
    if let Ok(list) = connection
        .call_method(
            Some(UPOWER),
            "/org/freedesktop/UPower",
            Some(UPOWER),
            "EnumerateDevices",
            &(),
        )
        .await
    {
        for path in list.body().deserialize::<Vec<OwnedObjectPath>>()? {
            read_accessory(&connection, path.as_str(), &mut devices).await;
        }
    }
    display["peripherals"] = serde_json::Value::Array(devices.values().cloned().collect());
    let mut previous = display.to_string();
    notifier.publish("battery", previous.clone());
    while let Some(message) = stream.next().await {
        let message = message?;
        let header = message.header();
        match header.member().map(|m| m.as_str()) {
            Some("DeviceAdded") => {
                let path = message.body().deserialize::<OwnedObjectPath>()?;
                read_accessory(&connection, path.as_str(), &mut devices).await;
            }
            Some("DeviceRemoved") => {
                let path = message.body().deserialize::<OwnedObjectPath>()?;
                devices.remove(path.as_str());
            }
            Some("PropertiesChanged") => {
                let Some(path) = header.path().map(|p| p.as_str()) else {
                    continue;
                };
                let (_, changed, invalidated) =
                    message
                        .body()
                        .deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>()?;
                if !changed.keys().chain(&invalidated).any(|key| {
                    matches!(
                        key.as_str(),
                        "IsPresent"
                            | "PowerSupply"
                            | "State"
                            | "TimeToEmpty"
                            | "TimeToFull"
                            | "Percentage"
                            | "Type"
                            | "Model"
                    )
                }) {
                    continue;
                }
                if path == DISPLAY {
                    display = snapshot(&connection, path).await;
                } else if path.starts_with("/org/freedesktop/UPower/devices/") {
                    read_accessory(&connection, path, &mut devices).await;
                }
            }
            _ => continue,
        }
        display["peripherals"] = serde_json::Value::Array(devices.values().cloned().collect());
        let next = display.to_string();
        if next != previous {
            previous = next;
            notifier.publish("battery", previous.clone());
        }
    }
    Ok(())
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

async fn read_accessory(
    connection: &Connection,
    path: &str,
    devices: &mut BTreeMap<String, serde_json::Value>,
) {
    let mut map = properties(connection, path).await;
    if take::<bool>(&mut map, "IsPresent")
        && !take::<bool>(&mut map, "PowerSupply")
        && map.contains_key("Percentage")
    {
        devices.insert(
            path.into(),
            json!({
                "id":path,
                "name":take::<String>(&mut map,"Model"),
                "kind":take::<u32>(&mut map,"Type"),
                "percent":take::<f64>(&mut map,"Percentage").round(),
                "state":take::<u32>(&mut map,"State"),
            }),
        );
    } else {
        devices.remove(path);
    }
}

async fn snapshot(connection: &Connection, path: &str) -> serde_json::Value {
    let mut map = properties(connection, path).await;
    let state = take::<u32>(&mut map, "State");
    let seconds = if state == CHARGING {
        take::<i64>(&mut map, "TimeToFull")
    } else {
        take::<i64>(&mut map, "TimeToEmpty")
    };
    json!({
        "present":take::<bool>(&mut map, "IsPresent"),
        "percent":take::<f64>(&mut map, "Percentage").round(),
        "charging":state == CHARGING || state == FULL,
        "state":state,
        "seconds":seconds,
    })
}
