use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use luft_identity::caller;
use zbus::message::Header;
use zbus::{Connection, fdo, interface};

use super::chime::ERROR;
use super::{Chime, Osd, Sound, sample};

const NAME: &str = "com.lantharos.Roof.Sounds";
const PATH: &str = "/com/lantharos/Roof/Sounds";
const PER_SECOND: usize = 4;
const KEY: &str = "keyboard-tap";

struct Sounds {
    osd: Osd,
    sender: Sender<Sound>,
    recent: Mutex<HashMap<String, Vec<Instant>>>,
}

pub(in crate::osd) async fn serve(
    bus: &Connection,
    osd: Osd,
    sender: Sender<Sound>,
) -> zbus::Result<()> {
    bus.object_server()
        .at(
            PATH,
            Sounds {
                osd,
                sender,
                recent: Mutex::default(),
            },
        )
        .await?;
    bus.request_name(NAME).await?;
    Ok(())
}

fn validate(name: &str) -> fdo::Result<()> {
    if name.is_empty()
        || name.len() > 64
        || name.starts_with('-')
        || !name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(fdo::Error::InvalidArgs(i18n::t!(
            crate::L10N,
            "sound-invalid-name"
        )));
    }
    Ok(())
}

impl Sounds {
    fn admit(&self, sender: &str) -> bool {
        let mut recent = self.recent.lock().expect("never poisoned");
        let now = Instant::now();
        recent.retain(|_, times| {
            times.retain(|when| now.duration_since(*when) < Duration::from_secs(1));
            !times.is_empty()
        });
        let times = recent.entry(sender.to_owned()).or_default();
        if times.len() >= PER_SECOND {
            return false;
        }
        times.push(now);
        true
    }
}

#[interface(name = "com.lantharos.Roof.Sounds")]
impl Sounds {
    /// While the screen is locked, only the lock screen's errors are played.
    /// The on-screen keyboard's keys are, however fast someone types.
    async fn play(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        name: String,
    ) -> fdo::Result<()> {
        validate(&name)?;
        let locked = self.osd.locked();
        let vouched = if locked {
            name == ERROR
        } else {
            name.starts_with(KEY)
        };
        let played = if vouched && caller::refuse_sandboxed(connection, &header).await.is_ok() {
            true
        } else {
            !locked
                && header
                    .sender()
                    .is_some_and(|sender| self.admit(sender.as_str()))
        };
        if played {
            let _ = self.sender.send(Sound::Chime(Chime::Named(name)));
        }
        Ok(())
    }

    async fn preview(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        name: String,
    ) -> fdo::Result<()> {
        caller::refuse_sandboxed(connection, &header).await?;
        validate(&name)?;
        let _ = self.sender.send(Sound::Chime(Chime::Preview(name)));
        Ok(())
    }

    async fn check(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        path: String,
    ) -> fdo::Result<&'static str> {
        caller::refuse_sandboxed(connection, &header).await?;
        Ok(
            blocking::unblock(move || match sample::decode(path.as_ref()) {
                Ok(_) => "playable",
                Err(sample::Error::TooLong) => "too-long",
                Err(sample::Error::Unplayable) => "unplayable",
            })
            .await,
        )
    }
}
