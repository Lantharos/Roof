use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use async_channel::Sender;
use settings::remember_sources;
use zbus::Connection;

pub(crate) struct RecentFeed {
    remember: Sender<Vec<(String, String)>>,
}

impl RecentFeed {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (remember, received) = async_channel::unbounded::<Vec<(String, String)>>();
        thread::Builder::new()
            .name("shell-recent-sources".into())
            .spawn(move || {
                let remembered = zbus::block_on(async {
                    let connection = Connection::session().await?;
                    while let Ok(sources) = received.recv().await {
                        if let Err(error) = remember_sources(&connection, &sources).await {
                            eprintln!("shell: recent input sources aren't remembered: {error}");
                        }
                    }
                    zbus::Result::Ok(())
                });
                if let Err(error) = remembered {
                    eprintln!("shell: recent input sources aren't remembered: {error}");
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
            let _ = self.remember.try_send(sources);
        }
        false
    }
}
