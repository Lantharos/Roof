use std::os::fd::{BorrowedFd, OwnedFd};
use std::sync::{Arc, OnceLock};
use std::thread;

use adler::{Feed, Update};
use feeds::outbox::{self, Inbox, Outbox};
use futures_lite::future;
use i18n::t;
use serde_json::{Value, json};
use zbus::Connection;

const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";

#[derive(Clone, Copy)]
enum Action {
    Suspend,
    Restart,
    ShutDown,
}

impl Action {
    fn asked(json: &str) -> Option<Self> {
        match serde_json::from_str::<Value>(json).ok()?.as_str()? {
            "suspend" => Some(Self::Suspend),
            "restart" => Some(Self::Restart),
            "power-off" => Some(Self::ShutDown),
            _ => None,
        }
    }

    fn method(self) -> &'static str {
        match self {
            Self::Suspend => "Suspend",
            Self::Restart => "Reboot",
            Self::ShutDown => "PowerOff",
        }
    }

    fn check(self) -> &'static str {
        match self {
            Self::Suspend => "CanSuspend",
            Self::Restart => "CanReboot",
            Self::ShutDown => "CanPowerOff",
        }
    }
}

/// Suspends, restarts or powers off when the interface posts what to do under
/// `power`, and says under `powerRefused` when that didn't go through. On the
/// login screen it also keeps the power button from logind, so pressing it
/// opens the power menu instead, and says under `powerChoices` which of them
/// the system allows.
pub(crate) struct Power {
    button: Arc<OnceLock<OwnedFd>>,
    outbox: Outbox,
    inbox: Inbox,
}

impl Power {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        Ok(Self {
            button: Arc::default(),
            outbox,
            inbox,
        })
    }

    pub(crate) fn holding_button() -> Result<Self, adler::Error> {
        let power = Self::start()?;
        let (button, outbox) = (power.button.clone(), power.outbox.clone());
        thread::Builder::new()
            .name("monument-power".into())
            .spawn(move || {
                let asked = zbus::block_on(async {
                    let bus = Connection::system().await?;
                    let (held, ()) =
                        future::zip(hold_button(&bus), tell_choices(&bus, &outbox)).await;
                    let _ = button.set(held?);
                    zbus::Result::Ok(())
                });
                if let Err(error) = asked {
                    eprintln!("monument: logind keeps the power button: {error}");
                }
            })?;
        Ok(power)
    }
}

async fn hold_button(bus: &Connection) -> zbus::Result<OwnedFd> {
    let reason = t!(crate::L10N, "greeter-power-button-reason");
    let what = ("handle-power-key", "Monument", reason.as_str(), "block");
    let fd: zbus::OwnedFd = bus
        .call_method(Some(LOGIN), LOGIN_PATH, Some(MANAGER), "Inhibit", &what)
        .await?
        .body()
        .deserialize()?;
    Ok(fd.into())
}

async fn tell_choices(bus: &Connection, outbox: &Outbox) {
    let mut allowed = [false; 3];
    for (allows, action) in
        allowed
            .iter_mut()
            .zip([Action::Suspend, Action::Restart, Action::ShutDown])
    {
        let answer = bus
            .call_method(Some(LOGIN), LOGIN_PATH, Some(MANAGER), action.check(), &())
            .await
            .and_then(|reply| reply.body().deserialize::<String>());
        *allows = matches!(answer.as_deref(), Ok("yes" | "challenge"));
    }
    let [suspend, restart, power_off] = allowed;
    outbox.send(
        "powerChoices",
        json!({ "suspend": suspend, "restart": restart, "powerOff": power_off }).to_string(),
    );
}

impl Feed for Power {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "power" {
            return false;
        }
        let Some(action) = Action::asked(json) else {
            return false;
        };
        let outbox = self.outbox.clone();
        thread::spawn(move || {
            let asked = zbus::block_on(async {
                Connection::system()
                    .await?
                    .call_method(
                        Some(LOGIN),
                        LOGIN_PATH,
                        Some(MANAGER),
                        action.method(),
                        &(true,),
                    )
                    .await
            });
            if let Err(error) = asked {
                eprintln!("monument: {} didn't go through: {error}", action.method());
                outbox.send(
                    "powerRefused",
                    json!({ "method": action.method() }).to_string(),
                );
            }
        });
        false
    }
}
