use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use status::startup;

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
            let spawned = thread::Builder::new()
                .name("roof-startup".into())
                .spawn(|| {
                    if let Err(error) = zbus::block_on(startup::confirm()) {
                        eprintln!("roof: this start of Luft couldn't be confirmed: {error}");
                    }
                });
            if let Err(error) = spawned {
                eprintln!("roof: couldn't start the startup check: {error}");
            }
        }
        false
    }
}
