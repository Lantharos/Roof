mod reader;
mod scans;
mod signals;

use std::os::fd::BorrowedFd;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use serde_json::json;
use zbus::Connection;

use crate::exchange::Exchange;
use feeds::outbox::{self, Inbox, Outbox};
use reader::{Begin, Reader, Start};
pub use scans::Scans;

#[derive(Clone, Copy, PartialEq)]
enum Verified {
    Match,
    NoMatch,
    Retry(&'static str),
    Unavailable,
}

impl Verified {
    fn from_result(result: &str) -> Option<Self> {
        Some(match result {
            "verify-match" => Self::Match,
            "verify-no-match" => Self::NoMatch,
            "verify-retry-scan" => Self::Retry("retry-scan"),
            "verify-swipe-too-short" => Self::Retry("swipe-too-short"),
            "verify-finger-not-centered" => Self::Retry("finger-not-centered"),
            "verify-remove-and-retry" => Self::Retry("remove-and-retry"),
            "verify-disconnected" | "verify-unknown-error" => Self::Unavailable,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Match => "match",
            Self::NoMatch => "no-match",
            Self::Retry(reason) => reason,
            Self::Unavailable => "unavailable",
        }
    }
}

enum Event {
    Account {
        user: String,
        enrolled: bool,
        password: bool,
    },
    Message {
        error: bool,
    },
    Verified(Verified),
    Ended(bool),
    Sleeping(bool),
    Lid(bool),
    Stop,
}

const MAX_RETRIES: u8 = 3;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Idle,
    Scanning,
    Shown(Verified),
}

/// Listens to the fingerprint reader beside another way of signing in, while
/// the account signing in has a fingerprint enrolled, and tells the interface
/// what it reads under `fingerprint`. The interface names a new account by
/// posting `{user, uid}` there. `start` begins one conversation in the
/// fingerprint way.
pub struct Fingerprint {
    inbox: Inbox,
    events: Sender<Event>,
}

impl Fingerprint {
    pub fn start<E: Exchange>(
        account: Option<(String, u32)>,
        start: impl Fn() -> E + Send + 'static,
    ) -> Result<Self, adler::Error> {
        let start: Start = Box::new(move || Box::new(start()));
        let (outbox, inbox) = outbox::channel()?;
        let (events, heard) = mpsc::channel();
        let (begins, begun) = mpsc::channel();
        let listening = events.clone();
        let following = events.clone();
        thread::Builder::new()
            .name("roof-fingerprint-reader".into())
            .spawn(move || reader::listen(&begun, &listening))?;
        thread::Builder::new()
            .name("roof-fingerprint".into())
            .spawn(move || {
                let followed = zbus::block_on(async {
                    let bus = Connection::system().await?;
                    let lid_closed = signals::lid_closed(&bus).await;
                    let watcher = Watcher::new(outbox, start, begins, lid_closed);
                    thread::Builder::new()
                        .name("roof-fingerprint-state".into())
                        .spawn(move || watcher.run(&heard))?;
                    if let Some((user, uid)) = account {
                        let _ = following.send(signals::account(&bus, user, uid).await);
                    }
                    signals::follow(&bus, &following).await
                });
                if let Err(error) = followed {
                    eprintln!("roof: the fingerprint reader stopped: {error}");
                }
            })?;
        Ok(Self { inbox, events })
    }

    pub fn stop(&self) {
        let _ = self.events.send(Event::Stop);
    }

    pub fn stopper(&self) -> impl FnOnce() + Send + 'static {
        let events = self.events.clone();
        move || {
            let _ = events.send(Event::Stop);
        }
    }
}

impl Drop for Fingerprint {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Feed for Fingerprint {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "fingerprint" {
            return false;
        }
        let Ok(named) = serde_json::from_str::<serde_json::Value>(json) else {
            return false;
        };
        let (Some(user), Some(uid)) = (named["user"].as_str(), named["uid"].as_u64()) else {
            return false;
        };
        let (user, uid, events) = (user.to_owned(), uid as u32, self.events.clone());
        let _ = thread::Builder::new()
            .name("roof-fingerprint-account".into())
            .spawn(move || {
                let asked = zbus::block_on(async {
                    let bus = Connection::system().await?;
                    zbus::Result::Ok(signals::account(&bus, user, uid).await)
                });
                match asked {
                    Ok(account) => drop(events.send(account)),
                    Err(error) => eprintln!("roof: couldn't ask about an account: {error}"),
                }
            });
        false
    }
}

struct Watcher {
    outbox: Outbox,
    start: Start,
    begins: Sender<Begin>,
    reader: Reader,
    user: Option<String>,
    password: bool,
    lid_closed: bool,
    asleep: bool,
    running: bool,
    restarting: bool,
    attempted: bool,
    confirmed: bool,
    retries: u8,
    state: State,
}

impl Watcher {
    fn new(outbox: Outbox, start: Start, begins: Sender<Begin>, lid_closed: bool) -> Self {
        Self {
            outbox,
            start,
            begins,
            reader: Reader::idle(),
            user: None,
            password: true,
            lid_closed,
            asleep: false,
            running: false,
            restarting: false,
            attempted: false,
            confirmed: false,
            retries: 0,
            state: State::Idle,
        }
    }

    fn run(mut self, heard: &Receiver<Event>) {
        self.announce();
        for event in heard {
            match event {
                Event::Account {
                    user,
                    enrolled,
                    password,
                } => {
                    self.user = enrolled.then_some(user);
                    self.password = password;
                    self.confirmed = false;
                    self.attempted = false;
                    self.retries = 0;
                    self.state = State::Idle;
                    self.restart();
                }
                Event::Message { error } if !error && self.state == State::Idle && self.running => {
                    self.show(State::Scanning);
                }
                Event::Message { .. } => {}
                Event::Verified(verified) if self.running && self.state != State::Idle => {
                    self.attempted = true;
                    self.retries = 0;
                    self.show(State::Shown(verified));
                }
                Event::Verified(_) => {}
                Event::Ended(true) => {
                    self.running = false;
                    self.confirmed = true;
                    self.reader = Reader::idle();
                    self.show(State::Shown(Verified::Match));
                }
                Event::Ended(false) => self.stopped(),
                Event::Sleeping(sleeping) => {
                    if self.asleep != sleeping {
                        self.asleep = sleeping;
                        if !sleeping {
                            self.retries = 0;
                        }
                        self.restart();
                    }
                }
                Event::Lid(closed) => {
                    if self.lid_closed != closed {
                        self.lid_closed = closed;
                        if !closed {
                            self.retries = 0;
                        }
                        self.restart();
                    }
                }
                Event::Stop => {
                    self.reader.cancel();
                    break;
                }
            }
        }
    }

    fn begin(&mut self) {
        let Some(user) = self.user.clone() else {
            return self.announce();
        };
        if self.running || self.asleep || self.lid_closed {
            return self.announce();
        }
        self.attempted = false;
        self.state = State::Idle;
        self.running = self.reader.begin(user, &self.start, &self.begins);
        self.announce();
    }

    fn restart(&mut self) {
        if self.running {
            self.restarting = true;
            self.reader.cancel();
            return;
        }
        self.begin();
    }

    fn stopped(&mut self) {
        let listened = self.state != State::Idle;
        let restarting = std::mem::take(&mut self.restarting);
        self.running = false;
        self.reader = Reader::idle();
        if restarting {
            return self.begin();
        }
        if listened && !self.attempted && self.retries < MAX_RETRIES {
            self.retries += 1;
            return self.begin();
        }
        if listened {
            self.state = State::Shown(Verified::Unavailable);
        }
        self.announce();
    }

    fn show(&mut self, state: State) {
        self.state = state;
        self.announce();
    }

    fn announce(&self) {
        let ready = !self.lid_closed;
        let state = match self.state {
            State::Idle if ready => "preparing",
            State::Idle => "idle",
            State::Scanning => "scanning",
            State::Shown(verified) => verified.name(),
        };
        self.outbox.send(
            "fingerprint",
            json!({
                "enrolled": self.user.is_some(),
                "state": state,
                "password": self.password,
                "confirmed": self.confirmed,
                "lidClosed": self.lid_closed,
            })
            .to_string(),
        );
    }
}
