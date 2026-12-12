use std::future::Future;
use std::thread;

use zbus::OwnedVariant;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use super::notifier::Notifier;

#[derive(Clone, Copy)]
pub(crate) enum Bus {
    System,
    Session,
}

pub(crate) fn watch<F, Fut>(name: &'static str, notifier: Notifier, watcher: F)
where
    F: FnOnce(Connection, Notifier) -> Fut + Send + 'static,
    Fut: Future<Output = zbus::Result<()>>,
{
    watch_on(Bus::System, name, notifier, watcher);
}

pub(crate) fn watch_on<F, Fut>(bus: Bus, name: &'static str, notifier: Notifier, watcher: F)
where
    F: FnOnce(Connection, Notifier) -> Fut + Send + 'static,
    Fut: Future<Output = zbus::Result<()>>,
{
    thread::Builder::new()
        .name(format!("roof-{name}"))
        .spawn(move || {
            let watched = zbus::block_on(async {
                let connection = match bus {
                    Bus::System => Connection::system().await?,
                    Bus::Session => Connection::session().await?,
                };
                watcher(connection, notifier).await
            });
            if let Err(error) = watched {
                eprintln!("roof-taskbar: no {name} status: {error}");
            }
        })
        .expect("threads start");
}

pub(crate) async fn changes(
    connection: &Connection,
    sender: &'static str,
) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(sender)
        .interface("org.freedesktop.DBus.Properties")
        .member("PropertiesChanged")
        .build()?;
    MessageStream::for_match_rule(rule, connection, None).await
}

pub(crate) async fn property<T>(
    connection: &Connection,
    destination: &str,
    path: &str,
    interface: &str,
    name: &str,
) -> Option<T>
where
    T: TryFrom<OwnedVariant>,
{
    let reply = connection
        .call_method(
            Some(destination),
            path,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(interface, name),
        )
        .await
        .ok()?;
    let value: OwnedVariant = reply.body().deserialize().ok()?;
    T::try_from(value).ok()
}
