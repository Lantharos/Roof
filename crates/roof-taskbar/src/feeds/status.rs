mod airplane;
mod battery;
mod bluetooth;
mod bus;
mod network;
mod sound;

use std::collections::HashMap;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::{Arc, Mutex};

use adler::{Feed, Update};
use rustix::pipe::{PipeFlags, pipe_with};

#[derive(Clone)]
pub(crate) struct Notifier {
    latest: Arc<Mutex<HashMap<&'static str, String>>>,
    wake: Arc<OwnedFd>,
}

impl Notifier {
    pub(crate) fn publish(&self, topic: &'static str, json: String) {
        let mut latest = self.latest.lock().expect("never poisoned");
        if latest.get(topic) != Some(&json) {
            latest.insert(topic, json);
            let _ = rustix::io::write(&*self.wake, &[1]);
        }
    }
}

pub(crate) struct Status {
    notifier: Notifier,
    woken: OwnedFd,
}

impl Status {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
        let notifier = Notifier {
            latest: Arc::default(),
            wake: Arc::new(wake),
        };
        bus::watch("network", notifier.clone(), network::watch);
        bus::watch("battery", notifier.clone(), battery::watch);
        bus::watch("bluetooth", notifier.clone(), bluetooth::watch);
        airplane::watch(notifier.clone());
        sound::watch(notifier.clone());
        Ok(Self { notifier, woken })
    }
}

impl Feed for Status {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        let mut buffer = [0u8; 64];
        while rustix::io::read(&self.woken, &mut buffer).is_ok_and(|read| read > 0) {}
        self.notifier
            .latest
            .lock()
            .expect("never poisoned")
            .drain()
            .map(|(topic, json)| Update { topic, json })
            .collect()
    }
}
