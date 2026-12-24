use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};

use luft_daylight::Coordinates;
use rustix::pipe::{PipeFlags, pipe_with};

pub(crate) enum Message {
    Located(Coordinates),
    Resumed,
    TimeZoneChanged,
    Pause(bool),
}

#[derive(Clone)]
pub(crate) struct Messages {
    sender: Sender<Message>,
    wake: Arc<OwnedFd>,
}

pub(crate) struct Inbox {
    receiver: Receiver<Message>,
    woken: OwnedFd,
}

pub(crate) fn channel() -> rustix::io::Result<(Messages, Inbox)> {
    let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
    let (sender, receiver) = mpsc::channel();
    let messages = Messages {
        sender,
        wake: wake.into(),
    };
    Ok((messages, Inbox { receiver, woken }))
}

impl Messages {
    pub(crate) fn send(&self, message: Message) {
        if self.sender.send(message).is_ok() {
            let _ = rustix::io::write(&*self.wake, &[1]);
        }
    }
}

impl Inbox {
    pub(crate) fn fd(&self) -> BorrowedFd<'_> {
        self.woken.as_fd()
    }

    pub(crate) fn drain(&self) -> Vec<Message> {
        let mut buffer = [0u8; 64];
        while rustix::io::read(&self.woken, &mut buffer).is_ok_and(|read| read > 0) {}
        self.receiver.try_iter().collect()
    }
}
