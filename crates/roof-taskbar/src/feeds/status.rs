mod airplane;
mod battery;
mod bluetooth;
mod network;
mod sound;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use adler::{Feed, Update};

pub(crate) use super::notifier::Notifier;

pub(crate) struct Status {
    notifier: Notifier,
    woken: OwnedFd,
}

impl Status {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        super::bus::watch("network", notifier.clone(), network::watch);
        super::bus::watch("battery", notifier.clone(), battery::watch);
        super::bus::watch("bluetooth", notifier.clone(), bluetooth::watch);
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
        self.notifier.drain(&self.woken)
    }
}
