use std::future::Future;
use std::thread;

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
    Fut: Future<Output = zbus::Result<()>>,
{
    watch_on(Bus::System, name, notifier, watcher);
}

pub fn watch_on<F, Fut>(bus: Bus, name: &'static str, notifier: Notifier, watcher: F)
where
    F: FnOnce(Connection, Notifier) -> Fut + Send + 'static,
    Fut: Future<Output = zbus::Result<()>>,
{
    thread::Builder::new()
        .name(format!("roof-{name}"))
        .spawn(move || {
            let watched = zbus::block_on(async {
                let connection = match bus {
                    Bus::System => bus::system().await?,
                    Bus::Session => bus::session().await?,
                };
                watcher(connection, notifier).await
            });
            if let Err(error) = watched {
                eprintln!("roof: no {name} status: {error}");
            }
        })
        .expect("threads start");
}
