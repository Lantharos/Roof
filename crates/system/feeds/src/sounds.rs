use std::os::fd::BorrowedFd;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use status::{bus, sounds};

/// Plays what an interface outside the shell posts under `sound`, a name in
/// the sound theme, through the shell.
pub struct Sounds(Sender<String>);

impl Sounds {
    pub fn start() -> Result<Self, adler::Error> {
        let (asked, waiting) = mpsc::channel();
        thread::Builder::new()
            .name("roof-sounds".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(play(&waiting)) {
                    eprintln!("roof: sounds can't be played: {error}");
                }
            })?;
        Ok(Self(asked))
    }
}

async fn play(waiting: &Receiver<String>) -> zbus::Result<()> {
    let session = bus::session().await?;
    for sound in waiting {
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
            let _ = self.0.send(sound);
        }
        false
    }
}
