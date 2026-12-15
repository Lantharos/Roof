mod act;
mod gather;

use std::env;
use std::io::Write;
use std::os::fd::BorrowedFd;
use std::sync::mpsc::{self, Sender};
use std::thread;

use adler::{Feed, Update};
use roof_status::outbox::{self, Inbox};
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
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "logout" => Self::Logout,
            "shutdown" => Self::Shutdown,
            "restart" => Self::Restart,
            "update-restart" => Self::UpdateRestart,
            "power" => Self::Power,
            _ => return None,
        })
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

impl Asked {
    pub(crate) fn from_args() -> Option<Self> {
        let mut args = env::args().skip(1);
        let kind = Kind::named(&args.next()?)?;
        let seconds = args.next()?.parse().ok()?;
        let inhibitors = args
            .map(|path| OwnedObjectPath::try_from(path).ok())
            .collect::<Option<_>>()?;
        Some(Self {
            kind,
            seconds,
            inhibitors,
        })
    }
}

pub(crate) enum Choice {
    Confirm {
        signal: String,
        install: bool,
        boot_options: bool,
    },
    Suspend,
}

pub(crate) struct Session {
    inbox: Inbox,
    choices: Sender<Choice>,
}

impl Session {
    pub(crate) fn start(asked: Asked) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (choices, chosen) = mpsc::channel();
        thread::Builder::new()
            .name("roof-session".into())
            .spawn(move || {
                zbus::block_on(async {
                    let buses = gather::Buses::connect().await;
                    outbox.send("session", gather::snapshot(&buses, &asked).await);
                    let _awake = act::keep_awake(&buses).await;
                    if let Ok(choice) = chosen.recv() {
                        answer(&act::carry_out(&buses, choice).await);
                    }
                });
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
        let Ok(said) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let choice = match (topic, said["signal"].as_str()) {
            ("suspend", _) => Choice::Suspend,
            ("answer", Some("Canceled")) => answer("Canceled"),
            ("answer", Some(signal)) => Choice::Confirm {
                signal: signal.to_owned(),
                install: said["install"].as_bool().unwrap_or(false),
                boot_options: said["bootOptions"].as_bool().unwrap_or(false),
            },
            _ => return false,
        };
        let _ = self.choices.send(choice);
        false
    }
}

fn answer(signal: &str) -> ! {
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{signal}");
    let _ = stdout.flush();
    std::process::exit(0);
}
