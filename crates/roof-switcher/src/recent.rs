use std::os::fd::BorrowedFd;
use std::sync::mpsc::{self, Sender};
use std::thread;

use adler::{Feed, Update};
use roof_settings::remember_sources;
use zbus::Connection;

pub(crate) struct RecentFeed {
    remember: Sender<Vec<(String, String)>>,
}

impl RecentFeed {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (remember, received) = mpsc::channel::<Vec<(String, String)>>();
        thread::Builder::new()
            .name("roof-recent-sources".into())
            .spawn(move || {
                let remembered = zbus::block_on(async {
                    let connection = Connection::session().await?;
                    for sources in received {
                        remember_sources(&connection, &sources).await?;
                    }
                    zbus::Result::Ok(())
                });
                if let Err(error) = remembered {
                    eprintln!("roof-switcher: recent input sources aren't remembered: {error}");
                }
            })?;
        Ok(Self { remember })
    }
}

impl Feed for RecentFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        Vec::new()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "recent" {
            return false;
        }
        if let Ok(sources) = serde_json::from_str(json) {
            let _ = self.remember.send(sources);
        }
        false
    }
}
