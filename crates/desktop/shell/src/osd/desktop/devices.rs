use settings::Snapshot;

use super::dconf;
use crate::osd::notice::{Notice, Osd};

const SEND_EVENTS: &str = "/org/gnome/desktop/peripherals/touchpad/send-events";

pub(crate) fn touchpad(osd: &Osd, enabled: Option<bool>) {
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
    let value = if enabled { "'enabled'" } else { "'disabled'" };
    dconf::write(SEND_EVENTS, value);
}
