mod reader;
mod signals;

use std::os::fd::BorrowedFd;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use serde_json::json;
use zbus::Connection;

use reader::Reader;
use roof_status::outbox::{self, Inbox, Outbox};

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
}

enum Event {
    Message { error: bool },
    Verified(Verified),
    Ended(bool),
    Sleeping(bool),
    Lid(bool),
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Idle,
    Scanning,
    Shown(Verified),
}

pub(crate) struct Fingerprint {
    inbox: Inbox,
}

impl Fingerprint {
    pub(crate) fn start(user: String, uid: u32) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (events, heard) = mpsc::channel();
        let (begins, begun) = mpsc::channel();
        let listening = events.clone();
        thread::Builder::new()
            .name("roof-fingerprint-reader".into())
            .spawn(move || reader::listen(&user, &begun, &listening))?;
        thread::Builder::new()
            .name("roof-fingerprint".into())
            .spawn(move || {
                let followed = zbus::block_on(async {
                    let bus = Connection::system().await?;
                    let (enrolled, password) = signals::enrolled(&bus, uid).await;
                    if !enrolled {
                        return Ok(());
                    }
                    let lid_closed = signals::lid_closed(&bus).await;
                    let watcher = Watcher::new(outbox, begins, password, lid_closed);
                    thread::Builder::new()
                        .name("roof-fingerprint-state".into())
                        .spawn(move || watcher.run(&heard))?;
                    signals::follow(&bus, &events).await
                });
                if let Err(error) = followed {
                    eprintln!("roof-lock: the fingerprint reader stopped: {error}");
                }
            })?;
        Ok(Self { inbox })
    }
}

impl Feed for Fingerprint {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }
}

struct Watcher {
    outbox: Outbox,
    begins: Sender<UnixStream>,
    reader: Reader,
    password: bool,
    lid_closed: bool,
    asleep: bool,
    running: bool,
    restarting: bool,
    attempted: bool,
    unlocked: bool,
    state: State,
}

impl Watcher {
    fn new(outbox: Outbox, begins: Sender<UnixStream>, password: bool, lid_closed: bool) -> Self {
        Self {
            outbox,
            begins,
            reader: Reader::idle(),
            password,
            lid_closed,
            asleep: false,
            running: false,
            restarting: false,
            attempted: false,
            unlocked: false,
            state: State::Idle,
        }
    }

    fn run(mut self, heard: &Receiver<Event>) {
        self.begin();
        for event in heard {
            match event {
                Event::Message { error } if !error && self.state == State::Idle && self.running => {
                    self.show(State::Scanning);
                }
                Event::Message { .. } => {}
                Event::Verified(verified) if self.running && self.state != State::Idle => {
                    self.attempted = true;
                    self.show(State::Shown(verified));
                }
                Event::Verified(_) => {}
                Event::Ended(true) => {
                    self.running = false;
                    self.unlocked = true;
                    self.reader = Reader::idle();
                    self.show(State::Shown(Verified::Match));
                }
                Event::Ended(false) => self.stopped(),
                Event::Sleeping(sleeping) => {
                    self.asleep = sleeping;
                    self.restart();
                }
                Event::Lid(closed) => {
                    self.lid_closed = closed;
                    self.restart();
                }
            }
        }
    }

    fn begin(&mut self) {
        if self.running || self.asleep || self.lid_closed {
            return self.announce();
        }
        self.attempted = false;
        self.state = State::Idle;
        match self.reader.begin(&self.begins) {
            Ok(()) => self.running = true,
            Err(error) => eprintln!("roof-lock: the fingerprint reader can't start: {error}"),
        }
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
        if restarting || (listened && !self.attempted) {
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
            State::Shown(Verified::Match) => "match",
            State::Shown(Verified::NoMatch) => "no-match",
            State::Shown(Verified::Retry(reason)) => reason,
            State::Shown(Verified::Unavailable) => "unavailable",
        };
        self.outbox.send(
            "fingerprint",
            json!({ "state": state, "password": self.password, "unlocked": self.unlocked })
                .to_string(),
        );
    }
}
