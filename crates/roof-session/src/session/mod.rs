mod act;
mod gather;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use adler::{Feed, Update};
use rustix::pipe::{PipeFlags, pipe_with};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    Logout,
    Shutdown,
    Restart,
}

impl Ending {
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "logout" => Some(Self::Logout),
            "shutdown" => Some(Self::Shutdown),
            "restart" => Some(Self::Restart),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Logout => "logout",
            Self::Shutdown => "shutdown",
            Self::Restart => "restart",
        }
    }
}

pub(crate) struct Choice {
    ending: Ending,
    install: bool,
    boot_options: bool,
}

#[derive(Clone)]
struct Outbox {
    updates: Arc<Mutex<Vec<Update>>>,
    wake: Arc<OwnedFd>,
}

impl Outbox {
    fn send(&self, topic: &'static str, json: String) {
        self.updates
            .lock()
            .expect("never poisoned")
            .push(Update { topic, json });
        let _ = rustix::io::write(&*self.wake, &[1]);
    }
}

pub(crate) struct Session {
    outbox: Outbox,
    woken: OwnedFd,
    choices: Sender<Choice>,
}

impl Session {
    pub(crate) fn start(ending: Ending) -> Result<Self, adler::Error> {
        let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
        let outbox = Outbox {
            updates: Arc::default(),
            wake: Arc::new(wake),
        };
        let (choices, chosen) = mpsc::channel();
        let worker = outbox.clone();
        thread::Builder::new()
            .name("roof-session".into())
            .spawn(move || {
                zbus::block_on(async {
                    let buses = gather::Buses::connect().await;
                    worker.send("session", gather::snapshot(&buses, ending).await);
                    let _awake = act::keep_awake(&buses).await;
                    while let Ok(choice) = chosen.recv() {
                        act::end(&buses, choice).await;
                        worker.send("finished", "true".into());
                    }
                });
            })?;
        Ok(Self {
            outbox,
            woken,
            choices,
        })
    }
}

impl Feed for Session {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        let mut buffer = [0u8; 64];
        while rustix::io::read(&self.woken, &mut buffer).is_ok_and(|read| read > 0) {}
        std::mem::take(&mut *self.outbox.updates.lock().expect("never poisoned"))
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "session" {
            return false;
        }
        let Ok(choice) = serde_json::from_str::<serde_json::Value>(json) else {
            return false;
        };
        let Some(ending) = choice["ending"].as_str().and_then(Ending::named) else {
            return false;
        };
        let _ = self.choices.send(Choice {
            ending,
            install: choice["install"].as_bool().unwrap_or(false),
            boot_options: choice["bootOptions"].as_bool().unwrap_or(false),
        });
        false
    }
}
