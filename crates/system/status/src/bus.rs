use std::time::Duration;

use zbus::message::Type;
use zbus::{Connection, MatchRule, OwnedVariant, connection};

const BUS: &str = "org.freedesktop.DBus";
const REPLY_TIMEOUT: Duration = Duration::from_secs(25);

/// A connection to the system bus on which a call fails when its reply takes too long.
pub async fn system() -> zbus::Result<Connection> {
    connection::Builder::system()
        .method_timeout(REPLY_TIMEOUT)
        .build()
        .await
}

/// A connection to the session bus on which a call fails when its reply takes too long.
pub async fn session() -> zbus::Result<Connection> {
    connection::Builder::session()
        .method_timeout(REPLY_TIMEOUT)
        .build()
        .await
}

/// Matches the changes of a service's properties.
pub fn changes(name: &str) -> zbus::Result<MatchRule<'_>> {
    MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(name)
        .interface("org.freedesktop.DBus.Properties")
        .member("PropertiesChanged")
        .build()
}

/// Matches a service starting or stopping.
pub fn owner(name: &str) -> zbus::Result<MatchRule<'_>> {
    MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .interface(BUS)
        .member("NameOwnerChanged")
        .arg(0, name)
        .build()
}

/// Matches anything leaving the bus.
pub fn departures() -> zbus::Result<MatchRule<'static>> {
    MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .interface(BUS)
        .member("NameOwnerChanged")
        .arg(2, "")
        .build()
}

pub async fn property<T>(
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
