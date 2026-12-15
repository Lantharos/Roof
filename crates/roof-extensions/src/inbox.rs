use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::{Arc, Mutex};

use rustix::pipe::{PipeFlags, pipe_with};

pub enum Message {
    Reply(u64, String),
    Failed(u64, String),
    Event(u64, String),
    Service(u64, String),
}

#[derive(Clone)]
pub struct Outbox {
    messages: Arc<Mutex<Vec<Message>>>,
    wake: Arc<OwnedFd>,
}

pub struct Inbox {
    outbox: Outbox,
    woken: OwnedFd,
}

pub fn channel() -> rustix::io::Result<(Outbox, Inbox)> {
    let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
    let outbox = Outbox {
        messages: Arc::default(),
        wake: Arc::new(wake),
    };
    Ok((outbox.clone(), Inbox { outbox, woken }))
}

impl Outbox {
    pub fn send(&self, message: Message) {
        self.messages.lock().expect("never poisoned").push(message);
        let _ = rustix::io::write(&*self.wake, &[1]);
    }

    pub fn answer(&self, id: u64, answered: Result<String, String>) {
        self.send(match answered {
            Ok(json) => Message::Reply(id, json),
            Err(error) => Message::Failed(id, error),
        });
    }
}

impl Inbox {
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.woken.as_fd()
    }

    pub fn drain(&self) -> Vec<Message> {
        let mut buffer = [0u8; 256];
        while rustix::io::read(&self.woken, &mut buffer).is_ok_and(|read| read > 0) {}
        std::mem::take(&mut *self.outbox.messages.lock().expect("never poisoned"))
    }
}
