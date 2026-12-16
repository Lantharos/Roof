use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::ext::idle_notify::v1::client::ext_idle_notification_v1::{
    self, ExtIdleNotificationV1,
};

use crate::wayland::{Heard, Watch};

impl Dispatch<ExtIdleNotificationV1, Watch> for Heard {
    fn event(
        heard: &mut Self,
        _: &ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        &watch: &Watch,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_idle_notification_v1::Event::Idled => heard.idled.push((watch, true)),
            ext_idle_notification_v1::Event::Resumed => heard.idled.push((watch, false)),
            _ => {}
        }
    }
}
