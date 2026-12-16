use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant};

use super::Memory;
use super::units;

const SYSTEMD: &str = "org.freedesktop.systemd1";
const SYSTEMD_PATH: &str = "/org/freedesktop/systemd1";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const UNIT_PATH: &str = "/org/freedesktop/systemd1/unit/";
const OOM_KILL: &str = "oom-kill";
const SETTLE: Duration = Duration::from_secs(1);

fn unescaped_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(at) = rest.find('_') {
        out.push_str(&rest[..at]);
        match rest
            .get(at + 1..at + 3)
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            Some(code) => {
                out.push(char::from(code));
                rest = &rest[at + 3..];
            }
            None => {
                out.push('_');
                rest = &rest[at + 1..];
            }
        }
    }
    out + rest
}

async fn peak(bus: &Connection, path: &str, interface: &str) -> u64 {
    let reply = bus
        .call_method(
            Some(SYSTEMD),
            path,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(interface, "MemoryPeak"),
        )
        .await;
    reply
        .ok()
        .and_then(|reply| reply.body().deserialize::<OwnedVariant>().ok())
        .and_then(|value| u64::try_from(value).ok())
        .unwrap_or(0)
}

impl Memory {
    pub(crate) async fn follow_units(&self, bus: &Connection) -> zbus::Result<()> {
        bus.call_method(Some(SYSTEMD), SYSTEMD_PATH, Some(MANAGER), "Subscribe", &())
            .await?;
        let changes = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SYSTEMD)
            .interface("org.freedesktop.DBus.Properties")
            .member("PropertiesChanged")
            .build()?;
        let removals = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SYSTEMD)
            .interface(MANAGER)
            .member("UnitRemoved")
            .build()?;
        let mut signals = futures_lite::stream::or(
            MessageStream::for_match_rule(changes, bus, None).await?,
            MessageStream::for_match_rule(removals, bus, None).await?,
        );
        while let Some(signal) = signals.next().await {
            let signal = signal?;
            let header = signal.header();
            if header
                .member()
                .is_some_and(|member| member == "UnitRemoved")
            {
                if let Ok((unit, _)) = signal
                    .body()
                    .deserialize::<(String, zbus::OwnedObjectPath)>()
                {
                    self.unit_removed(&unit).await;
                }
                continue;
            }
            let Some(path) = header.path().map(|path| path.to_string()) else {
                continue;
            };
            let Ok((interface, changed, _)) =
                signal
                    .body()
                    .deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>()
            else {
                continue;
            };
            let killed = changed
                .get("Result")
                .and_then(|result| String::try_from(result.try_clone().ok()?).ok())
                .is_some_and(|result| result == OOM_KILL);
            if killed && (interface.ends_with(".Scope") || interface.ends_with(".Service")) {
                self.oom_killed(bus, &path, &interface).await;
            }
        }
        Ok(())
    }

    async fn oom_killed(&self, bus: &Connection, path: &str, interface: &str) {
        let Some(unit) = path.strip_prefix(UNIT_PATH).map(unescaped_path) else {
            return;
        };
        if units::app_of(&unit).is_none() {
            return;
        }
        let peak = peak(bus, path, interface).await;
        let memory = self.clone();
        thread::spawn(move || {
            thread::sleep(SETTLE);
            let holder = match memory.open_windows().recently_closed(&unit) {
                Some((app, name)) => units::holder(&unit, &app, &name),
                None => units::holder_of_unit(&unit),
            };
            zbus::block_on(memory.show_closed(&holder, peak));
        });
    }
}
