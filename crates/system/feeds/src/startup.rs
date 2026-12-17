use std::os::fd::BorrowedFd;
use std::path::Path;
use std::thread;

use adler::{Feed, Update};
use zbus::Connection;

const ON_TRIAL: &str =
    "/sys/firmware/efi/efivars/LoaderBootCountPath-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";
const CONFIRMED: &str = "/run/trustd/startup-confirmed";
const TRUST: &str = "com.lantharos.Trust1";

pub struct Startup {
    pending: bool,
}

impl Default for Startup {
    fn default() -> Self {
        Self {
            pending: Path::new(ON_TRIAL).exists() && !Path::new(CONFIRMED).exists(),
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
                    if let Err(error) = zbus::block_on(confirm()) {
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

async fn confirm() -> zbus::Result<()> {
    Connection::system()
        .await?
        .call_method(
            Some(TRUST),
            "/com/lantharos/Trust1",
            Some(TRUST),
            "ConfirmStartup",
            &(),
        )
        .await?;
    Ok(())
}
