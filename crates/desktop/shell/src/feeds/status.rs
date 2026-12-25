mod airplane;
mod sound;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use adler::{Feed, Update};

pub(crate) use feeds::Notifier;
use feeds::{battery, bus};

pub(crate) struct Status {
    notifier: Notifier,
    woken: OwnedFd,
}

impl Status {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        bus::watch("battery", notifier.clone(), battery::watch);
        bus::watch_on(
            bus::Bus::Session,
            "airplane",
            notifier.clone(),
            airplane::watch,
        );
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
