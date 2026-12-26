use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use async_channel::Sender;
use settings::remember_sources;
use status::bus;

const FORGOTTEN: &str = "recent input sources aren't remembered";

pub(crate) struct RecentFeed {
    remember: Sender<Vec<(String, String)>>,
}

impl RecentFeed {
    pub(crate) fn start() -> Self {
        let (remember, received) = async_channel::unbounded::<Vec<(String, String)>>();
        bus::run(FORGOTTEN, async move || {
            let session = bus::session().await?;
            while let Ok(sources) = received.recv().await {
                if let Err(error) = remember_sources(&session, &sources).await {
                    eprintln!("roof: {FORGOTTEN}: {error}");
                }
            }
            zbus::Result::Ok(())
        });
        Self { remember }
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
