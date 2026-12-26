use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use status::{bus, startup};

pub struct Startup {
    pending: bool,
}

impl Default for Startup {
    fn default() -> Self {
        Self {
            pending: startup::on_trial(),
        }
    }
}

impl Feed for Startup {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        if self.pending {
            vec![Update {
                topic: "startupTrial",
                json: "true".into(),
            }]
        } else {
            Vec::new()
        }
    }

    fn receive(&mut self, topic: &str, _: &str) -> bool {
        if topic == "startupReady" && std::mem::take(&mut self.pending) {
            bus::run("this start of Luft couldn't be confirmed", startup::confirm);
        }
        false
    }
}
