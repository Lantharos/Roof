use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::thread;

use futures_lite::StreamExt;
use rustix::event::{PollFd, PollFlags, poll};
use settings::Watcher;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant};

use super::{Brightness, session};

pub(super) const SENSORS: &str = "net.hadess.SensorProxy";
pub(super) const SENSORS_PATH: &str = "/net/hadess/SensorProxy";
pub(super) const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const BUS: &str = "org.freedesktop.DBus";
const AMBIENT_ENABLED: &str = "/com/lantharos/kestrel/power/ambient-enabled";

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
    thread::Builder::new()
        .name("osd-light".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(follow_sensor(&sender)) {
                eprintln!("shell: the light sensor can't be followed: {error}");
            }
        })
        .expect("threads start");
    thread::Builder::new()
        .name("osd-light-setting".into())
        .spawn(move || {
            if let Err(error) = follow_setting(&setting) {
                eprintln!("shell: automatic brightness can't follow its setting: {error}");
            }
        })
        .expect("threads start");
    thread::Builder::new()
        .name("osd-light-session".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(session::follow(&session)) {
                eprintln!(
                    "shell: automatic brightness can't tell when the session is in front: {error}"
                );
            }
        })
        .expect("threads start");
}

fn follow_setting(sender: &Sender<Brightness>) -> Result<(), adler::Error> {
    let watcher = Watcher::new()?;
    let mut known = None;
    loop {
        let enabled = watcher.snapshot().flag(AMBIENT_ENABLED, true);
        if known != Some(enabled) {
            known = Some(enabled);
            if sender
                .send(Brightness::Light(Light::Enabled(enabled)))
                .is_err()
            {
                return Ok(());
            }
        }
        poll(&mut [PollFd::new(&watcher.fd(), PollFlags::IN)], None)?;
        watcher.drain();
    }
}

async fn follow_sensor(sender: &Sender<Brightness>) -> zbus::Result<()> {
    let system = Connection::system().await?;
    let owners = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .interface(BUS)
        .member("NameOwnerChanged")
        .arg(0, SENSORS)
        .build()?;
    let changes = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SENSORS)
        .path(SENSORS_PATH)
        .interface(PROPERTIES)
        .member("PropertiesChanged")
        .build()?;
    let owners = MessageStream::for_match_rule(owners, &system, None).await?;
    let changes = MessageStream::for_match_rule(changes, &system, None).await?;
    let mut signals = owners.or(changes);
    let send = |light| sender.send(Brightness::Light(light)).is_ok();
    if !send(Light::Present(present(&system).await)) {
        return Ok(());
    }
    while let Some(signal) = signals.next().await {
        let signal = signal?;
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
    Ok(())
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
