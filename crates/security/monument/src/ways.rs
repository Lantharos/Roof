use std::os::fd::BorrowedFd;
use std::path::{Path, PathBuf};
use std::{env, fs, thread};

use adler::{Feed, Update};
use auth::Ways;
use feeds::outbox::{self, Inbox};
use serde_json::json;
use zbus::Connection;

const LAST: &str = "kestrel/sign-in-method";

/// How the account that locked the screen signs in, best way first, under
/// `ways`, with the way it unlocked with last. The interface posts the way
/// someone unlocks with there, to open on it next time.
pub(crate) struct OwnWays {
    inbox: Inbox,
}

impl OwnWays {
    pub(crate) fn start(uid: u32) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        thread::Builder::new()
            .name("monument-ways".into())
            .spawn(move || {
                let last = last().and_then(|path| fs::read_to_string(path).ok());
                let followed = zbus::block_on(async {
                    let bus = Connection::system().await?;
                    Ways::follow(&bus, uid, |ways| {
                        let told = json!({ "ways": ways.list(), "last": last });
                        outbox.send("ways", told.to_string());
                    })
                    .await
                });
                if let Err(error) = followed {
                    eprintln!("monument: the ways to sign in can't be followed: {error}");
                }
            })?;
        Ok(Self { inbox })
    }
}

impl Feed for OwnWays {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic == "ways"
            && let Ok(way) = serde_json::from_str::<String>(json)
            && let Some(path) = last()
            && let Err(error) = remember(&path, &way)
        {
            eprintln!("monument: the way to unlock wasn't remembered: {error}");
        }
        false
    }
}

fn last() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".local/state")))
        .map(|state| state.join(LAST))
}

fn remember(path: &Path, way: &str) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, way)
}
