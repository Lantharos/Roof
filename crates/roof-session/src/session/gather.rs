use std::env;

use roof_settings::{Person, Snapshot};
use serde_json::{Value, json};
use zbus::{Connection, OwnedObjectPath, OwnedVariant};

use super::{Asked, Kind};

const UPDATER: &str = "com.lantharos.Updater1";
const UPDATER_PATH: &str = "/com/lantharos/Updater1";
const VERSION_LABEL: &str = "org.opencontainers.image.version";
pub(super) const SESSION_MANAGER: &str = "org.gnome.SessionManager";
pub(super) const SESSION_MANAGER_PATH: &str = "/org/gnome/SessionManager";
const INHIBITOR: &str = "org.gnome.SessionManager.Inhibitor";
const BLOCKS_LOGOUT: u32 = 1;
pub(super) const LOGIN: &str = "org.freedesktop.login1";
pub(super) const LOGIN_PATH: &str = "/org/freedesktop/login1";
pub(super) const LOGIN_MANAGER: &str = "org.freedesktop.login1.Manager";
const LOGIN_SESSION: &str = "org.freedesktop.login1.Session";
const MOST_PEOPLE: usize = 5;
const UPOWER: &str = "org.freedesktop.UPower";
const DISPLAY_DEVICE: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const POWER_DEVICE: &str = "org.freedesktop.UPower.Device";
const CHARGING: u32 = 1;
const FULLY_CHARGED: u32 = 4;
const LOW_BATTERY: f64 = 30.0;
const UNAVAILABLE: u32 = 0;
const LOGOUT_DISABLED: &str = "/org/gnome/desktop/lockdown/disable-log-out";

type LoginSession = (String, u32, String, String, OwnedObjectPath);

pub(super) struct Buses {
    pub(super) system: Option<Connection>,
    pub(super) session: Option<Connection>,
}

impl Buses {
    pub(super) async fn connect() -> Self {
        Self {
            system: Connection::system().await.ok(),
            session: Connection::session().await.ok(),
        }
    }
}

pub(super) async fn call<R>(
    bus: &Connection,
    destination: &str,
    path: &str,
    interface: &str,
    method: &str,
    body: &(impl serde::Serialize + zbus::zvariant::DynamicType),
) -> Option<R>
where
    R: for<'d> serde::Deserialize<'d> + zbus::zvariant::Type,
{
    let reply = bus
        .call_method(Some(destination), path, Some(interface), method, body)
        .await
        .ok()?;
    reply.body().deserialize().ok()
}

async fn property<T: TryFrom<OwnedVariant>>(
    bus: &Connection,
    destination: &str,
    path: &str,
    interface: &str,
    name: &str,
) -> Option<T> {
    let value: OwnedVariant = call(
        bus,
        destination,
        path,
        "org.freedesktop.DBus.Properties",
        "Get",
        &(interface, name),
    )
    .await?;
    T::try_from(value).ok()
}

pub(super) async fn snapshot(buses: &Buses, asked: &Asked) -> String {
    let mut found = json!({
        "kind": asked.kind.name(),
        "seconds": asked.seconds,
        "user": Person::current().map(|person| person.name),
        "update": null,
        "apps": [],
        "people": [],
        "batteryLow": false,
        "bootOptions": false,
        "actions": null,
    });
    if let Some(bus) = &buses.system {
        found["update"] = staged_update(bus).await;
        if asked.kind.lists_people() {
            found["people"] = other_people(bus).await.into();
        }
        found["batteryLow"] = battery_low(bus).await.into();
        found["bootOptions"] = boot_options(bus).await.into();
    }
    if let Some(bus) = &buses.session {
        found["apps"] = busy_apps(bus, &asked.inhibitors).await.into();
        if asked.kind == Kind::Power {
            found["actions"] = power_actions(bus).await;
        }
    }
    found.to_string()
}

async fn power_actions(bus: &Connection) -> Value {
    let available = async |method: &str| {
        let answer: Option<(u32,)> = call(
            bus,
            SESSION_MANAGER,
            SESSION_MANAGER_PATH,
            SESSION_MANAGER,
            method,
            &(),
        )
        .await;
        answer.is_some_and(|(availability,)| availability != UNAVAILABLE)
    };
    json!({
        "powerOff": available("CanShutdown").await,
        "restart": available("CanReboot").await,
        "suspend": available("CanSuspend").await,
        "logout": !Snapshot::current().flag(LOGOUT_DISABLED, false),
    })
}

async fn staged_update(bus: &Connection) -> Value {
    let Some((status,)): Option<(String,)> =
        call(bus, UPDATER, UPDATER_PATH, UPDATER, "Status", &()).await
    else {
        return Value::Null;
    };
    let Ok(status) = serde_json::from_str::<Value>(&status) else {
        return Value::Null;
    };
    let staged = &status["host"]["status"]["staged"];
    let booted = &status["host"]["status"]["booted"];
    let followed = |deployment: &Value| deployment["image"]["image"]["image"].clone();
    if staged.is_null() || followed(staged) != followed(booted) {
        return Value::Null;
    }
    let digest = staged["image"]["imageDigest"].as_str().unwrap_or_default();
    let label = &status["configs"][digest]["config"]["Labels"][VERSION_LABEL];
    let version = if label.is_string() {
        label.clone()
    } else {
        staged["image"]["version"].clone()
    };
    let download_only = staged["downloadOnly"].as_bool().unwrap_or(false);
    json!({ "version": version, "scheduled": !download_only, "prepared": download_only })
}

async fn busy_apps(bus: &Connection, inhibitors: &[OwnedObjectPath]) -> Vec<Value> {
    let mut apps = Vec::new();
    for inhibitor in inhibitors {
        let path = inhibitor.as_str();
        let flags: Option<(u32,)> =
            call(bus, SESSION_MANAGER, path, INHIBITOR, "GetFlags", &()).await;
        if !flags.is_some_and(|(flags,)| flags & BLOCKS_LOGOUT != 0) {
            continue;
        }
        let id: Option<(String,)> =
            call(bus, SESSION_MANAGER, path, INHIBITOR, "GetAppId", &()).await;
        let reason: Option<(String,)> =
            call(bus, SESSION_MANAGER, path, INHIBITOR, "GetReason", &()).await;
        if let (Some((id,)), Some((reason,))) = (id, reason) {
            apps.push(json!({ "id": id.trim_end_matches(".desktop"), "reason": reason }));
        }
    }
    apps
}

async fn other_people(bus: &Connection) -> Vec<Value> {
    let Some((sessions,)): Option<(Vec<LoginSession>,)> =
        call(bus, LOGIN, LOGIN_PATH, LOGIN_MANAGER, "ListSessions", &()).await
    else {
        return Vec::new();
    };
    let own = env::var("XDG_SESSION_ID").ok();
    let mut people = Vec::new();
    for (id, _, user, _, path) in sessions {
        let path = path.as_str();
        let read =
            async |name: &str| property::<String>(bus, LOGIN, path, LOGIN_SESSION, name).await;
        let class = read("Class").await.unwrap_or_default();
        let state = read("State").await.unwrap_or_default();
        if class != "user" || state == "closing" || Some(&id) == own.as_ref() {
            continue;
        }
        let remote = property::<bool>(bus, LOGIN, path, LOGIN_SESSION, "Remote")
            .await
            .unwrap_or(false);
        let console = read("Type").await.as_deref() == Some("tty");
        let person = Person::named(&user);
        people.push(json!({
            "name": person.as_ref().map_or(user.clone(), |person| person.name.clone()),
            "icon": person
                .and_then(|person| person.icon)
                .map(|icon| icon.to_string_lossy().into_owned()),
            "remote": remote,
            "console": console,
        }));
        if people.len() == MOST_PEOPLE {
            break;
        }
    }
    people
}

async fn battery_low(bus: &Connection) -> bool {
    let read = async |name: &str| {
        property::<OwnedVariant>(bus, UPOWER, DISPLAY_DEVICE, POWER_DEVICE, name).await
    };
    let present = read("IsPresent")
        .await
        .and_then(|value| bool::try_from(value).ok())
        .unwrap_or(false);
    let state = read("State")
        .await
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0);
    let percent = read("Percentage")
        .await
        .and_then(|value| f64::try_from(value).ok())
        .unwrap_or(100.0);
    present && state != CHARGING && state != FULLY_CHARGED && percent < LOW_BATTERY
}

async fn boot_options(bus: &Connection) -> bool {
    let answer: Option<(String,)> = call(
        bus,
        LOGIN,
        LOGIN_PATH,
        LOGIN_MANAGER,
        "CanRebootToBootLoaderMenu",
        &(),
    )
    .await;
    matches!(
        answer.as_ref().map(|(answer,)| answer.as_str()),
        Some("yes" | "challenge")
    )
}
