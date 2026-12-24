use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::{Arc, Mutex};

use rustix::pipe::{PipeFlags, pipe_with};

pub enum Message {
    Graphics(std::os::unix::net::UnixDatagram),
    Reply(u64, String),
    Failed(u64, String),
    Event(u64, String),
    Service(u64, String),
}

#[derive(Default)]
struct Queue {
    messages: Vec<Message>,
    bytes: usize,
    lines: usize,
    closed: bool,
}

#[derive(Clone)]
pub struct Outbox {
    messages: Arc<Mutex<Queue>>,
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
    pub fn process_line(&self, id: u64, line: String) -> bool {
        let mut queue = self.messages.lock().expect("never poisoned");
        if queue.bytes + line.len() > 32 << 20 || queue.lines >= 4096 {
            return false;
        }
        queue.bytes += line.len();
        queue.lines += 1;
        queue.messages.push(Message::Event(id, line));
        let _ = rustix::io::write(&*self.wake, &[1]);
        true
    }

    pub fn send(&self, message: Message) {
        self.messages
            .lock()
            .expect("never poisoned")
            .messages
            .push(message);
        let _ = rustix::io::write(&*self.wake, &[1]);
    }

    pub fn close(&self) {
        self.messages.lock().expect("never poisoned").closed = true;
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

    pub fn drain(&self) -> Option<Vec<Message>> {
        let mut buffer = [0u8; 256];
        while rustix::io::read(&self.woken, &mut buffer).is_ok_and(|read| read > 0) {}
        let queue = std::mem::take(&mut *self.outbox.messages.lock().expect("never poisoned"));
        (!queue.closed).then_some(queue.messages)
    }
}
