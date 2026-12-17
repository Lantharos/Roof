use std::collections::HashMap;

use futures_lite::{StreamExt, stream};
use zbus::message::Type;
use zbus::proxy::{Builder, CacheProperties};
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant, Proxy};

pub(crate) const BACKLIGHT: Device = Device {
    name: "com.lantharos.Settings.KeyboardLight",
    path: "/com/lantharos/Settings/KeyboardLight",
};
pub(crate) const RADIOS: Device = Device {
    name: "com.lantharos.Settings.Rfkill",
    path: "/com/lantharos/Settings/Rfkill",
};
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

pub(crate) struct Device {
    name: &'static str,
    path: &'static str,
}

impl Device {
    pub(crate) async fn proxy(&self, bus: &Connection) -> zbus::Result<Proxy<'static>> {
        Builder::new(bus)
            .destination(self.name)
            .path(self.path)
            .interface(self.name)
            .cache_properties(CacheProperties::No)
            .build()
            .await
    }

    pub(crate) async fn state(&self, bus: &Connection) -> zbus::Result<State> {
        let reply = bus
            .call_method(
                Some(self.name),
                self.path,
                Some(PROPERTIES),
                "GetAll",
                &self.name,
            )
            .await?;
        Ok(State(reply.body().deserialize()?))
    }

    pub(crate) async fn watch(
        &self,
        bus: &Connection,
        publish: impl Fn(State),
    ) -> zbus::Result<()> {
        let properties = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(self.name)
            .path(self.path)
            .interface(PROPERTIES)
            .member("PropertiesChanged")
            .arg(0, self.name)
            .build()?;
        let owner = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.DBus")
            .interface("org.freedesktop.DBus")
            .member("NameOwnerChanged")
            .arg(0, self.name)
            .build()?;
        let mut events = stream::or(
            MessageStream::for_match_rule(properties, bus, None).await?,
            MessageStream::for_match_rule(owner, bus, None).await?,
        );
        loop {
            publish(self.state(bus).await.unwrap_or_default());
            if events.next().await.is_none() {
                return Ok(());
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct State(HashMap<String, OwnedVariant>);

impl State {
    pub(crate) fn flag(&self, key: &str) -> bool {
        self.0
            .get(key)
            .and_then(|value| bool::try_from(value).ok())
            .unwrap_or(false)
    }

    pub(crate) fn number(&self, key: &str) -> i32 {
        self.0
            .get(key)
            .and_then(|value| i32::try_from(value).ok())
            .unwrap_or(0)
    }
}
