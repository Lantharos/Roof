use std::os::fd::BorrowedFd;
use std::sync::mpsc;
use std::thread;

use adler::{Feed, Update};
use serde_json::json;
use zbus::Connection;

use super::{Event, signals};
use feeds::outbox::{self, Inbox, Outbox};

/// What the fingerprint reader reads while a sign-in conversation of its own
/// listens to it, as on the login screen, under `scans`: each result with a
/// count, so the same result read twice is heard twice, and whether the lid
/// is closed.
pub struct Scans {
    inbox: Inbox,
}

impl Scans {
    pub fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (events, heard) = mpsc::channel();
        thread::Builder::new()
            .name("roof-fingerprint-scans".into())
            .spawn(move || {
                let followed = zbus::block_on(async {
                    let bus = Connection::system().await?;
                    let lid_closed = signals::lid_closed(&bus).await;
                    thread::Builder::new()
                        .name("roof-fingerprint-results".into())
                        .spawn(move || tell(&outbox, lid_closed, &heard))?;
                    signals::follow(&bus, &events).await
                });
                if let Err(error) = followed {
                    eprintln!("roof: the fingerprint reader stopped: {error}");
                }
            })?;
        Ok(Self { inbox })
    }
}

impl Feed for Scans {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }
}

fn tell(outbox: &Outbox, mut lid_closed: bool, heard: &mpsc::Receiver<Event>) {
    let mut read = 0u64;
    let mut result = None;
    let announce = |result: Option<&str>, read: u64, lid_closed: bool| {
        outbox.send(
            "scans",
            json!({ "result": result, "read": read, "lidClosed": lid_closed }).to_string(),
        );
    };
    announce(result, read, lid_closed);
    for event in heard {
        match event {
            Event::Verified(verified) => {
                read += 1;
                result = Some(verified.name());
            }
            Event::Lid(closed) => lid_closed = closed,
            _ => continue,
        }
        announce(result, read, lid_closed);
    }
}
