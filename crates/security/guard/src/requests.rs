use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};

use rustix::pipe::{PipeFlags, pipe_with};

pub(crate) enum Request {
    Lock,
    Sleeping(Option<OwnedFd>),
    Woke,
    StopRecording(u64),
}

#[derive(Clone)]
pub(crate) struct Requests {
    sender: Sender<Request>,
    wake: Arc<OwnedFd>,
}

pub(crate) struct Inbox {
    receiver: Receiver<Request>,
    woken: OwnedFd,
}

pub(crate) fn channel() -> rustix::io::Result<(Requests, Inbox)> {
    let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
    let (sender, receiver) = mpsc::channel();
    Ok((
        Requests {
            sender,
            wake: wake.into(),
        },
        Inbox { receiver, woken },
    ))
}

impl Requests {
    pub(crate) fn send(&self, request: Request) {
        if self.sender.send(request).is_ok() {
            let _ = rustix::io::write(&*self.wake, &[1]);
        }
    }
}

impl Inbox {
    pub(crate) fn fd(&self) -> BorrowedFd<'_> {
        self.woken.as_fd()
    }

    pub(crate) fn drain(&self) -> Vec<Request> {
        let mut buffer = [0u8; 64];
        while rustix::io::read(&self.woken, &mut buffer).is_ok_and(|read| read > 0) {}
        self.receiver.try_iter().collect()
    }
}
