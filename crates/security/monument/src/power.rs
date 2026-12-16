use std::os::fd::{BorrowedFd, OwnedFd};
use std::thread;

use adler::{Feed, Update};
use i18n::t;
use serde_json::Value;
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
}

/// Suspends, restarts or powers off when the interface posts what to do under
/// `power`. On the login screen it also keeps the power button from logind,
/// so pressing it opens the power menu instead.
pub(crate) struct Power {
    _button: Option<OwnedFd>,
}

impl Power {
    pub(crate) fn start() -> Self {
        Self { _button: None }
    }

    pub(crate) fn holding_button() -> Self {
        let held = zbus::block_on(async {
            let reason = t!(crate::L10N, "greeter-power-button-reason");
            let what = ("handle-power-key", "Monument", reason.as_str(), "block");
            let fd: zbus::OwnedFd = Connection::system()
                .await?
                .call_method(Some(LOGIN), LOGIN_PATH, Some(MANAGER), "Inhibit", &what)
                .await?
                .body()
                .deserialize()?;
            zbus::Result::Ok(OwnedFd::from(fd))
        });
        Self {
            _button: held
                .inspect_err(|error| eprintln!("monument: logind keeps the power button: {error}"))
                .ok(),
        }
    }
}

impl Feed for Power {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        Vec::new()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "power" {
            return false;
        }
        let Some(action) = Action::asked(json) else {
            return false;
        };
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
            }
        });
        false
    }
}
