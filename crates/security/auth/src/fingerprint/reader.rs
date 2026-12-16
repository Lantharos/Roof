use std::sync::mpsc::{Receiver, Sender};

use super::Event;
use crate::exchange::{Exchange, Halt, Reply, SessionStart};

const WAY: &str = "fingerprint";

pub(super) type Start = Box<dyn Fn() -> Box<dyn Exchange> + Send>;

pub(super) enum Job {
    Converse(String, Box<dyn Exchange>),
    StartSession(SessionStart),
}

pub(super) struct Reader {
    halt: Option<Halt>,
}

impl Reader {
    pub(super) fn idle() -> Self {
        Self { halt: None }
    }

    pub(super) fn begin(&mut self, user: String, start: &Start, jobs: &Sender<Job>) -> bool {
        let exchange = start();
        self.halt = Some(exchange.halt());
        jobs.send(Job::Converse(user, exchange)).is_ok()
    }

    pub(super) fn cancel(&mut self) {
        if let Some(halt) = self.halt.take() {
            halt.stop();
        }
    }
}

pub(super) fn listen(jobs: &Receiver<Job>, events: &Sender<Event>) {
    let mut confirmed: Option<Box<dyn Exchange>> = None;
    for job in jobs {
        let event = match job {
            Job::Converse(user, mut exchange) => {
                let ended = converse(&user, exchange.as_mut(), events);
                let _ = exchange.cancel();
                confirmed = ended.then_some(exchange);
                Event::Ended(ended)
            }
            Job::StartSession(start) => Event::Started(
                confirmed
                    .take()
                    .is_some_and(|mut exchange| start.on(exchange.as_mut()).is_ok()),
            ),
        };
        if events.send(event).is_err() {
            return;
        }
    }
}

fn converse(user: &str, exchange: &mut dyn Exchange, events: &Sender<Event>) -> bool {
    let mut reply = exchange.begin(user, Some(WAY));
    loop {
        match reply {
            Ok(Reply::Success) => return true,
            Ok(Reply::Message { error, .. }) => {
                let _ = events.send(Event::Message { error });
                reply = exchange.acknowledge();
            }
            _ => return false,
        }
    }
}
