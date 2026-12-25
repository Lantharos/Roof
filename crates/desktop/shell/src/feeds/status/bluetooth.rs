use std::collections::HashMap;

use status::signals::Signals;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, OwnedObjectPath, OwnedVariant};

use super::Notifier;

const BLUEZ: &str = "org.bluez";
const DEVICE: &str = "org.bluez.Device1";

type Objects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedVariant>>>;

pub(crate) async fn watch(connection: Connection, notifier: Notifier) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BLUEZ)
        .build()?;
    let mut signals = Signals::follow(&connection, [rule]).await?;
    loop {
        let connected = signals.during(connected(&connection)).await;
        notifier.publish("bluetooth", connected.to_string());
        while !signals.changed().await?.iter().any(relevant) {}
    }
}

fn relevant(message: &Message) -> bool {
    if message.header().member().map(|member| member.as_str()) != Some("PropertiesChanged") {
        return true;
    }
    message
        .body()
        .deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>()
        .is_ok_and(|(interface, changed, _)| {
            interface == DEVICE && changed.contains_key("Connected")
        })
}

async fn connected(connection: &Connection) -> bool {
    let Ok(reply) = connection
        .call_method(
            Some(BLUEZ),
            "/",
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        )
        .await
    else {
        return false;
    };
    let Ok(objects) = reply.body().deserialize::<Objects>() else {
        return false;
    };
    objects
        .values()
        .filter_map(|interfaces| interfaces.get(DEVICE)?.get("Connected"))
        .any(|value| bool::try_from(value).unwrap_or(false))
}
