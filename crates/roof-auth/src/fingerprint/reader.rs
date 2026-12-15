use std::sync::mpsc::{Receiver, Sender};

use super::Event;
use crate::exchange::{Exchange, Halt, Reply};

const WAY: &str = "fingerprint";

pub(super) type Start = Box<dyn Fn() -> Box<dyn Exchange> + Send>;

pub(super) struct Reader {
    halt: Option<Halt>,
}

impl Reader {
    pub(super) fn idle() -> Self {
        Self { halt: None }
    }

    pub(super) fn begin(
        &mut self,
        user: String,
        start: &Start,
        begins: &Sender<(String, Box<dyn Exchange>)>,
    ) -> bool {
        let exchange = start();
        self.halt = Some(exchange.halt());
        begins.send((user, exchange)).is_ok()
    }

    pub(super) fn cancel(&mut self) {
        if let Some(halt) = self.halt.take() {
            halt.stop();
        }
    }
}

pub(super) fn listen(begins: &Receiver<(String, Box<dyn Exchange>)>, events: &Sender<Event>) {
    for (user, mut exchange) in begins {
        let ended = converse(&user, exchange.as_mut(), events);
        let _ = exchange.cancel();
        if events.send(Event::Ended(ended)).is_err() {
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
