mod ambient;
mod session;

use std::collections::HashMap;
use std::sync::mpsc::Sender;

use async_io::Async;
use settings::Watcher;
use status::bus::{self, Signals, owner};
use zbus::message::Type;
use zbus::{Connection, MatchRule, OwnedVariant};

use super::Brightness;
pub(super) use ambient::Ambient;

const SENSORS: &str = "net.hadess.SensorProxy";
const SENSORS_PATH: &str = "/net/hadess/SensorProxy";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const AMBIENT_ENABLED: &str = "/com/lantharos/luft/power/ambient-enabled";

pub(crate) enum Light {
    Enabled(bool),
    Present(bool),
    Level(f64),
    DisplaysOn(bool),
    SessionActive(bool),
}

pub(super) fn follow(sender: Sender<Brightness>) {
    let setting = sender.clone();
    let session = sender.clone();
    bus::run("the light sensor can't be followed", move || {
        follow_sensor(sender)
    });
    bus::run("automatic brightness can't follow its setting", move || {
        follow_setting(setting)
    });
    bus::run(
        "automatic brightness can't tell when the session is in front",
        move || session::follow(session),
    );
}

async fn follow_setting(sender: Sender<Brightness>) -> Result<(), adler::Error> {
    let watcher = Async::new(Watcher::new()?)?;
    let mut known = None;
    loop {
        let enabled = watcher.get_ref().snapshot().flag(AMBIENT_ENABLED, true);
        if known != Some(enabled) {
            known = Some(enabled);
            if sender
                .send(Brightness::Light(Light::Enabled(enabled)))
                .is_err()
            {
                return Ok(());
            }
        }
        watcher.readable().await?;
        watcher.get_ref().drain();
    }
}

async fn follow_sensor(sender: Sender<Brightness>) -> zbus::Result<()> {
    let system = bus::system().await?;
    let changes = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SENSORS)
        .path(SENSORS_PATH)
        .interface(PROPERTIES)
        .member("PropertiesChanged")
        .build()?;
    let signals = Signals::follow(&system, [owner(SENSORS)?, changes]).await?;
    let send = |light| sender.send(Brightness::Light(light)).is_ok();
    if !send(Light::Present(present(&system).await)) {
        return Ok(());
    }
    loop {
        let signal = signals.next().await?;
        let sent = if signal
            .header()
            .member()
            .is_some_and(|member| member == "NameOwnerChanged")
        {
            send(Light::Present(false)) && send(Light::Present(present(&system).await))
        } else {
            let (_, changed, _): (String, HashMap<String, OwnedVariant>, Vec<String>) =
                signal.body().deserialize()?;
            changed
                .into_iter()
                .all(|(name, value)| match name.as_str() {
                    "HasAmbientLight" => {
                        bool::try_from(value).is_ok_and(|has| send(Light::Present(has)))
                    }
                    "LightLevel" => {
                        f64::try_from(value).is_ok_and(|level| send(Light::Level(level)))
                    }
                    _ => true,
                })
        };
        if !sent {
            return Ok(());
        }
    }
}

async fn present(system: &Connection) -> bool {
    let asked = system
        .call_method(
            Some(SENSORS),
            SENSORS_PATH,
            Some(PROPERTIES),
            "Get",
            &(SENSORS, "HasAmbientLight"),
        )
        .await;
    asked
        .and_then(|reply| reply.body().deserialize::<OwnedVariant>())
        .is_ok_and(|value| bool::try_from(value).unwrap_or(false))
}
