use settings::Snapshot;
use zbus::Connection;

use crate::osd::notice::{Notice, Osd};
use crate::osd::system::store;

const SEND_EVENTS: &str = "/org/gnome/desktop/peripherals/touchpad/send-events";

pub(crate) async fn touchpad(session: &Connection, osd: &Osd, enabled: Option<bool>) {
    let enabled = enabled.unwrap_or_else(|| {
        Snapshot::current()
            .text(SEND_EVENTS)
            .is_some_and(|events| events != "enabled")
    });
    osd.show(Notice::icon(if enabled {
        "input-touchpad"
    } else {
        "touchpad-disabled"
    }));
    let value = if enabled { "enabled" } else { "disabled" };
    store(session, SEND_EVENTS, Some(value.into())).await;
}
