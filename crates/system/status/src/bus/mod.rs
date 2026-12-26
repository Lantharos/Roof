mod shared;
mod signals;

use serde::Serialize;
use zbus::message::{Flags, Type};
use zbus::{Connection, DynamicType, MatchRule, Message, OwnedVariant};

pub use shared::{exposed, own, run, serve, session, spawn, start, system};
pub use signals::Signals;

const BUS: &str = "org.freedesktop.DBus";

/// Matches the changes of the properties of a service's objects, which are all below a path.
pub fn changes<'a>(name: &'a str, path: &'a str) -> zbus::Result<MatchRule<'a>> {
    MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(name)
        .path_namespace(path)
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

/// Calls a method of an app without waiting for its reply, which a hung app never sends.
pub async fn tell<B>(
    connection: &Connection,
    destination: &str,
    path: &str,
    interface: &str,
    method: &str,
    body: &B,
) where
    B: Serialize + DynamicType,
{
    let told = async {
        let message = Message::method_call(path, method)
            .destination(destination)
            .interface(interface)
            .with_flags(Flags::NO_REPLY_EXPECTED)
            .build(body)?;
        connection.send(&message).await
    };
    if let Err(error) = told.await {
        eprintln!("roof: {destination} wasn't told {method}: {error}");
    }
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
