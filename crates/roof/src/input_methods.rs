use std::io;
use std::os::fd::{AsFd, BorrowedFd};

use settings::Watcher;

use crate::part::Part;

const IBUS: &str = "/usr/libexec/ibus-ui-gtk3";
const ARGS: &[&str] = &[
    "--enable-wayland-im",
    "--exec-daemon",
    "--daemon-args",
    "--panel disable",
];

pub(crate) struct InputMethods {
    settings: Watcher,
}

impl InputMethods {
    pub(crate) fn follow() -> io::Result<Self> {
        Ok(Self {
            settings: Watcher::new()?,
        })
    }

    pub(crate) fn update(&self, parts: &mut Vec<Part>) {
        self.settings.drain();
        let running = parts.iter().position(|part| part.runs(IBUS));
        match (self.settings.snapshot().has_input_methods(), running) {
            (true, None) => parts.push(Part::lasting(IBUS.into()).with(ARGS)),
            (false, Some(running)) => drop(parts.remove(running)),
            _ => {}
        }
    }
}

impl AsFd for InputMethods {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.settings.fd()
    }
}
