mod airplane;
mod bluetooth;
mod network;
mod sound;
pub(super) mod vpn;
pub(super) mod wired;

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
        bus::watch("vpn", notifier.clone(), vpn::watch);
        bus::watch("network", notifier.clone(), network::watch);
        bus::watch("battery", notifier.clone(), battery::watch);
        bus::watch("bluetooth", notifier.clone(), bluetooth::watch);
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
