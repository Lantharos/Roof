use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::{Arc, Mutex};

use adler::Update;
use rustix::pipe::{PipeFlags, pipe_with};

#[derive(Clone)]
pub struct Outbox {
    updates: Arc<Mutex<Vec<Update>>>,
    wake: Arc<OwnedFd>,
}

pub struct Inbox {
    outbox: Outbox,
    woken: OwnedFd,
}

pub fn channel() -> Result<(Outbox, Inbox), adler::Error> {
    let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
    let outbox = Outbox {
        updates: Arc::default(),
        wake: Arc::new(wake),
    };
    Ok((outbox.clone(), Inbox { outbox, woken }))
}

impl Outbox {
    pub fn send(&self, topic: &'static str, json: String) {
        self.updates
            .lock()
            .expect("never poisoned")
            .push(Update { topic, json });
        let _ = rustix::io::write(&*self.wake, &[1]);
    }
}

impl Inbox {
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.woken.as_fd()
    }

    pub fn drain(&self) -> Vec<Update> {
        let mut buffer = [0u8; 64];
        while rustix::io::read(&self.woken, &mut buffer).is_ok_and(|read| read > 0) {}
        std::mem::take(&mut *self.outbox.updates.lock().expect("never poisoned"))
    }
}
