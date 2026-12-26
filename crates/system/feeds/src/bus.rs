use std::future::Future;

use status::bus;
use zbus::Connection;

use crate::Notifier;

#[derive(Clone, Copy)]
pub enum Bus {
    System,
    Session,
}

pub fn watch<F, Fut>(name: &'static str, notifier: Notifier, watcher: F)
where
    F: FnOnce(Connection, Notifier) -> Fut + Send + 'static,
    Fut: Future<Output = zbus::Result<()>> + 'static,
{
    watch_on(Bus::System, name, notifier, watcher);
}

pub fn watch_on<F, Fut>(bus: Bus, name: &'static str, notifier: Notifier, watcher: F)
where
    F: FnOnce(Connection, Notifier) -> Fut + Send + 'static,
    Fut: Future<Output = zbus::Result<()>> + 'static,
{
    bus::run(format!("no {name} status"), async move || {
        let connection = match bus {
            Bus::System => bus::system().await?,
            Bus::Session => bus::session().await?,
        };
        watcher(connection, notifier).await
    });
}
