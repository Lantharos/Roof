use async_channel::Sender;
use zbus::message::Header;
use zbus::{Connection, fdo};

use super::commands::Command;
use super::items::Items;

pub(super) const ITEM_PATH: &str = "/StatusNotifierItem";
pub(super) const WATCHER: &str = "org.kde.StatusNotifierWatcher";
pub(super) const WATCHER_PATH: &str = "/StatusNotifierWatcher";

pub(super) struct Watcher {
    pub(super) items: Items,
    pub(super) commands: Sender<Command>,
}

#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    async fn register_status_notifier_item(
        &self,
        service: &str,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<()> {
        let sender = header
            .sender()
            .ok_or_else(|| fdo::Error::InvalidArgs("the call has no sender".into()))?
            .to_string();
        let (bus, path) = if service.starts_with('/') {
            (sender, service.to_owned())
        } else {
            let owner = owner(connection, service).await.unwrap_or(sender);
            (owner, ITEM_PATH.to_owned())
        };
        if self.items.full(&bus) {
            return Err(fdo::Error::InvalidArgs(
                "the app has too many tray items".into(),
            ));
        }
        let _ = self.commands.try_send(Command::Refresh(bus, path));
        Ok(())
    }

    async fn register_status_notifier_host(&self, _service: &str) -> fdo::Result<()> {
        Err(fdo::Error::NotSupported(
            "only one tray host is supported".into(),
        ))
    }

    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> Vec<String> {
        self.items.ids()
    }

    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        0
    }
}

async fn owner(connection: &Connection, name: &str) -> Option<String> {
    if name.starts_with(':') {
        return Some(name.to_owned());
    }
    let reply = connection
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "GetNameOwner",
            &(name,),
        )
        .await
        .ok()?;
    reply.body().deserialize::<String>().ok()
}
