use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use status::{bus, sounds};

/// Plays what an interface outside the shell posts under `sound`, a name in
/// the sound theme, through the shell.
pub struct Sounds(Sender<String>);

impl Sounds {
    pub fn start() -> Self {
        let (asked, waiting) = async_channel::unbounded();
        bus::run("sounds can't be played", move || play(waiting));
        Self(asked)
    }
}

async fn play(waiting: Receiver<String>) -> zbus::Result<()> {
    let session = bus::session().await?;
    while let Ok(sound) = waiting.recv().await {
        sounds::play(&session, &sound).await;
    }
    Ok(())
}

impl Feed for Sounds {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        Vec::new()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic == "sound"
            && let Ok(sound) = serde_json::from_str(json)
        {
            let _ = self.0.try_send(sound);
        }
        false
    }
}
