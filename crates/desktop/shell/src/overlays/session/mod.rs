mod act;
mod dialog;
mod gather;
mod update;

use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use async_channel::Sender;
use feeds::outbox::{self, Inbox};
use serde_json::Value;
use zbus::OwnedObjectPath;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Logout,
    Shutdown,
    Restart,
    UpdateRestart,
    Power,
}

impl Kind {
    const ALL: [Self; 5] = [
        Self::Logout,
        Self::Shutdown,
        Self::Restart,
        Self::UpdateRestart,
        Self::Power,
    ];

    fn numbered(number: u32) -> Option<Self> {
        Self::ALL.get(number as usize).copied()
    }

    fn name(self) -> &'static str {
        match self {
            Self::Logout => "logout",
            Self::Shutdown => "shutdown",
            Self::Restart => "restart",
            Self::UpdateRestart => "update-restart",
            Self::Power => "power",
        }
    }

    fn lists_people(self) -> bool {
        self != Self::Logout
    }
}

pub(crate) struct Asked {
    kind: Kind,
    seconds: u32,
    inhibitors: Vec<OwnedObjectPath>,
}

pub(crate) enum Choice {
    Confirm {
        signal: String,
        install: bool,
        boot_options: bool,
    },
    Cancel,
    Suspend,
}

/// The dialog that confirms signing out, restarting or powering off, which
/// the session manager opens through `org.gnome.SessionManager.EndSessionDialog`.
pub(crate) struct Session {
    inbox: Inbox,
    choices: Sender<Choice>,
}

impl Session {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (choices, chosen) = async_channel::unbounded();
        thread::Builder::new()
            .name("shell-session".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(dialog::serve(outbox, chosen)) {
                    eprintln!("shell: the end-session dialog can't be shown: {error}");
                }
            })?;
        Ok(Self { inbox, choices })
    }
}

impl Feed for Session {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if !matches!(topic, "suspend" | "answer") {
            return false;
        }
        let Ok(said) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let choice = match (topic, said["signal"].as_str()) {
            ("suspend", _) => Choice::Suspend,
            ("answer", Some("Canceled")) => Choice::Cancel,
            ("answer", Some(signal)) => Choice::Confirm {
                signal: signal.to_owned(),
                install: said["install"].as_bool().unwrap_or(false),
                boot_options: said["bootOptions"].as_bool().unwrap_or(false),
            },
            _ => return false,
        };
        let _ = self.choices.try_send(choice);
        false
    }
}
