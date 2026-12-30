use std::sync::{Arc, Mutex};

use async_channel::Sender;
use luft_identity::caller::luft_program;
use serde_json::Value;
use zbus::message::Header;
use zbus::{Connection, fdo, interface};

use super::Command;
use super::store::Store;

const LOCKER: &str = "/usr/libexec/roof/monument";
pub(super) const LOCK_PATH: &str = "/com/lantharos/Roof/LockScreen";
pub(super) const LOCK_INTERFACE: &str = "com.lantharos.Roof.LockScreen";

#[derive(Clone)]
pub(super) struct LockScreen {
    pub(super) store: Arc<Mutex<Store>>,
    pub(super) media: Arc<Mutex<String>>,
    pub(super) commands: Sender<Command>,
}

#[interface(name = "com.lantharos.Roof.LockScreen")]
impl LockScreen {
    async fn summary(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<(String, String)> {
        self.admit(&header, connection).await?;
        let notices = self.store.lock().expect("never poisoned").unseen_json();
        let media = self.media.lock().expect("never poisoned").clone();
        Ok((notices, media))
    }

    async fn control(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        action: String,
    ) -> fdo::Result<()> {
        self.admit(&header, connection).await?;
        let method = match action.as_str() {
            "previous" => "Previous",
            "toggle" => "PlayPause",
            "next" => "Next",
            _ => return Err(fdo::Error::InvalidArgs(action)),
        };
        let media = self.media.lock().expect("never poisoned").clone();
        let player: Value = serde_json::from_str(&media).unwrap_or_default();
        if let Some(bus) = player["bus"].as_str() {
            let _ = self
                .commands
                .try_send(Command::Media(bus.to_owned(), method));
        }
        Ok(())
    }
}

impl LockScreen {
    async fn admit(&self, header: &Header<'_>, connection: &Connection) -> fdo::Result<()> {
        luft_program(connection, header, &[LOCKER])
            .await
            .map(drop)
            .ok_or_else(|| fdo::Error::AccessDenied("only the lock screen may ask".into()))
    }
}
