use std::collections::HashMap;
use std::os::fd::OwnedFd;
use std::sync::{Arc, Mutex};

use adler::Update;
use rustix::pipe::{PipeFlags, pipe_with};

#[derive(Default)]
struct Topics {
    waiting: HashMap<&'static str, String>,
    read: HashMap<&'static str, String>,
}

/// Hands the latest state of each topic to the thread that reads it, leaving out what that
/// thread already has.
#[derive(Clone)]
pub struct Notifier {
    topics: Arc<Mutex<Topics>>,
    wake: Arc<OwnedFd>,
}

impl Notifier {
    pub fn new() -> Result<(Self, OwnedFd), adler::Error> {
        let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
        let notifier = Self {
            topics: Arc::default(),
            wake: Arc::new(wake),
        };
        Ok((notifier, woken))
    }

    pub fn publish(&self, topic: &'static str, json: String) {
        let mut topics = self.topics.lock().expect("never poisoned");
        if topics.read.get(topic) == Some(&json) {
            topics.waiting.remove(topic);
        } else if topics.waiting.get(topic) != Some(&json) {
            topics.waiting.insert(topic, json);
            let _ = rustix::io::write(&*self.wake, &[1]);
        }
    }

    /// Publishes something that happened, which counts again when it repeats.
    pub fn announce(&self, topic: &'static str, json: String) {
        self.topics
            .lock()
            .expect("never poisoned")
            .read
            .remove(topic);
        self.publish(topic, json);
    }

    pub fn drain(&self, woken: &OwnedFd) -> Vec<Update> {
        let mut buffer = [0u8; 64];
        while rustix::io::read(woken, &mut buffer).is_ok_and(|read| read > 0) {}
        let mut topics = self.topics.lock().expect("never poisoned");
        let Topics { waiting, read } = &mut *topics;
        waiting
            .drain()
            .map(|(topic, json)| {
                read.insert(topic, json.clone());
                Update { topic, json }
            })
            .collect()
    }
}
