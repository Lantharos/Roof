use std::cell::Cell;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use futures_lite::StreamExt;
use settings::Snapshot;
use zbus::message::Type;
use zbus::proxy::MethodFlags;
use zbus::{Connection, MatchRule, MessageStream};

use super::uncached;
use crate::osd::notice::Osd;

const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const HOSTNAME: &str = "org.freedesktop.hostname1";
const HOSTNAME_PATH: &str = "/org/freedesktop/hostname1";
const BUTTON_ACTION: &str = "/com/lantharos/luft/power/power-button-action";
const SKIP_INHIBITORS: u64 = 1 << 4;
const WAKE_PRESS: Duration = Duration::from_secs(3);
const AVAILABLE: [&str; 5] = [
    "yes",
    "challenge",
    "inhibited",
    "inhibitor-blocked",
    "challenge-inhibitor-blocked",
];

#[derive(Clone, Copy)]
pub(crate) enum Sleep {
    Suspend,
    Hibernate,
    PowerOff,
}

impl Sleep {
    fn name(self) -> &'static str {
        match self {
            Self::Suspend => "Suspend",
            Self::Hibernate => "Hibernate",
            Self::PowerOff => "PowerOff",
        }
    }
}

pub(super) struct Power {
    woke: Arc<Mutex<Option<Instant>>>,
    virtual_machine: Cell<Option<bool>>,
}

impl Power {
    pub(super) fn follow(system: Connection) -> Self {
        let woke = Arc::new(Mutex::new(None));
        let following = woke.clone();
        thread::Builder::new()
            .name("osd-sleep".into())
            .spawn(move || {
                let followed = zbus::block_on(async {
                    let rule = MatchRule::builder()
                        .msg_type(Type::Signal)
                        .sender(LOGIN)
                        .interface(MANAGER)
                        .member("PrepareForSleep")
                        .build()?;
                    let mut signals = MessageStream::for_match_rule(rule, &system, None).await?;
                    while let Some(signal) = signals.next().await {
                        if signal?.body().deserialize::<bool>() == Ok(false) {
                            *following.lock().expect("never poisoned") = Some(Instant::now());
                        }
                    }
                    Ok::<_, zbus::Error>(())
                });
                if let Err(error) = followed {
                    eprintln!("shell: waking can't be followed: {error}");
                }
            })
            .expect("threads start");
        Self {
            woke,
            virtual_machine: Cell::default(),
        }
    }

    fn just_woke(&self) -> bool {
        self.woke
            .lock()
            .expect("never poisoned")
            .is_some_and(|woke| woke.elapsed() < WAKE_PRESS)
    }

    async fn is_virtual(&self, system: &Connection) -> bool {
        if let Some(known) = self.virtual_machine.get() {
            return known;
        }
        let chassis = match uncached(system, HOSTNAME, HOSTNAME_PATH, HOSTNAME).await {
            Ok(hostname) => hostname.get_property::<String>("Chassis").await.ok(),
            Err(_) => None,
        };
        let known = chassis.as_deref() == Some("vm");
        self.virtual_machine.set(Some(known));
        known
    }

    pub(super) async fn button(&self, system: &Connection, session: &Connection, osd: &Osd) {
        if self.just_woke() {
            return;
        }
        let action = Snapshot::current()
            .text(BUTTON_ACTION)
            .unwrap_or_else(|| "interactive".into());
        if action == "nothing" {
            return;
        }
        if self.is_virtual(system).await {
            sleep(system, Sleep::PowerOff, false).await;
            return;
        }
        match action.as_str() {
            "interactive" => ask(session, osd).await,
            "hibernate" => {
                self.sleep_or_ask(system, session, osd, Sleep::Hibernate)
                    .await
            }
            _ => {
                self.sleep_or_ask(system, session, osd, Sleep::Suspend)
                    .await
            }
        }
    }

    pub(super) async fn sleep_or_ask(
        &self,
        system: &Connection,
        session: &Connection,
        osd: &Osd,
        action: Sleep,
    ) {
        let answer = match uncached(system, LOGIN, LOGIN_PATH, MANAGER).await {
            Ok(manager) => manager
                .call::<_, _, String>(format!("Can{}", action.name()).as_str(), &())
                .await
                .unwrap_or_default(),
            Err(_) => String::new(),
        };
        if !AVAILABLE.contains(&answer.as_str()) || !sleep(system, action, !osd.locked()).await {
            ask(session, osd).await;
        }
    }
}

async fn sleep(system: &Connection, action: Sleep, interactive: bool) -> bool {
    let flags = match action {
        Sleep::PowerOff => 0,
        _ => SKIP_INHIBITORS,
    };
    let method = format!("{}WithFlags", action.name());
    let asked = match uncached(system, LOGIN, LOGIN_PATH, MANAGER).await {
        Ok(manager) => {
            let allowed = if interactive {
                MethodFlags::ALLOW_INTERACTIVE_AUTH
            } else {
                MethodFlags::empty()
            };
            manager
                .call_with_flags::<_, _, ()>(method.as_str(), allowed, &(flags,))
                .await
                .map(drop)
        }
        Err(error) => Err(error),
    };
    if let Err(error) = &asked {
        eprintln!(
            "shell: the computer couldn't {}: {error}",
            action.name().to_lowercase()
        );
    }
    asked.is_ok()
}

async fn ask(session: &Connection, osd: &Osd) {
    if osd.locked() {
        osd.ask_power();
    } else {
        super::ending::ask(session, super::Ending::PowerOptions).await;
    }
}
