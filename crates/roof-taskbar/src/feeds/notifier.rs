use std::collections::HashMap;
use std::os::fd::OwnedFd;
use std::sync::{Arc, Mutex};

use adler::Update;
use rustix::pipe::{PipeFlags, pipe_with};

#[derive(Clone)]
pub(crate) struct Notifier {
    latest: Arc<Mutex<HashMap<&'static str, String>>>,
    wake: Arc<OwnedFd>,
}

impl Notifier {
    pub(crate) fn new() -> Result<(Self, OwnedFd), adler::Error> {
        let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
        let notifier = Self {
            latest: Arc::default(),
            wake: Arc::new(wake),
        };
        Ok((notifier, woken))
    }

    pub(crate) fn publish(&self, topic: &'static str, json: String) {
        let mut latest = self.latest.lock().expect("never poisoned");
        if latest.get(topic) != Some(&json) {
            latest.insert(topic, json);
            let _ = rustix::io::write(&*self.wake, &[1]);
        }
    }

    pub(crate) fn drain(&self, woken: &OwnedFd) -> Vec<Update> {
        let mut buffer = [0u8; 64];
        while rustix::io::read(woken, &mut buffer).is_ok_and(|read| read > 0) {}
        self.latest
            .lock()
            .expect("never poisoned")
            .drain()
            .map(|(topic, json)| Update { topic, json })
            .collect()
    }
}
