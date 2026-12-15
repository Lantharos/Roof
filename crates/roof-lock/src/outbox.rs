use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::{Arc, Mutex};

use adler::Update;
use rustix::pipe::{PipeFlags, pipe_with};

#[derive(Clone)]
pub(crate) struct Outbox {
    updates: Arc<Mutex<Vec<Update>>>,
    wake: Arc<OwnedFd>,
}

pub(crate) struct Inbox {
    outbox: Outbox,
    woken: OwnedFd,
}

pub(crate) fn channel() -> Result<(Outbox, Inbox), adler::Error> {
    let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
    let outbox = Outbox {
        updates: Arc::default(),
        wake: Arc::new(wake),
    };
    Ok((outbox.clone(), Inbox { outbox, woken }))
}

impl Outbox {
    pub(crate) fn send(&self, topic: &'static str, json: String) {
        self.updates
            .lock()
            .expect("never poisoned")
            .push(Update { topic, json });
        let _ = rustix::io::write(&*self.wake, &[1]);
    }
}

impl Inbox {
    pub(crate) fn fd(&self) -> BorrowedFd<'_> {
        self.woken.as_fd()
    }

    pub(crate) fn drain(&self) -> Vec<Update> {
        let mut buffer = [0u8; 64];
        while rustix::io::read(&self.woken, &mut buffer).is_ok_and(|read| read > 0) {}
        std::mem::take(&mut *self.outbox.updates.lock().expect("never poisoned"))
    }
}
