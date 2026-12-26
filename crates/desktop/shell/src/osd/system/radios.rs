use std::cell::Cell;
use std::time::{Duration, Instant};

use i18n::t;
use zbus::Connection;

use crate::devices::RADIOS;
use crate::osd::notice::{Notice, Osd};

const DEBOUNCE: Duration = Duration::from_secs(1);

#[derive(Clone, Copy)]
pub(crate) enum Radio {
    All,
    Bluetooth,
}

#[derive(Default)]
pub(super) struct Radios {
    pressed: Cell<Option<Instant>>,
}

impl Radios {
    pub(super) async fn toggle(&self, session: &Connection, osd: &Osd, radio: Radio) {
        if self.pressed.get().is_some_and(|at| at.elapsed() < DEBOUNCE) {
            return;
        }
        self.pressed.set(Some(Instant::now()));
        if let Err(error) = toggle(session, osd, radio).await {
            eprintln!("shell: the radios didn't change: {error}");
        }
    }
}

async fn toggle(session: &Connection, osd: &Osd, radio: Radio) -> zbus::Result<()> {
    let (available, hardware, mode) = match radio {
        Radio::All => ("HasAirplaneMode", "HardwareAirplaneMode", "AirplaneMode"),
        Radio::Bluetooth => (
            "BluetoothHasAirplaneMode",
            "BluetoothHardwareAirplaneMode",
            "BluetoothAirplaneMode",
        ),
    };
    let state = RADIOS.state(session).await?;
    if !state.flag(available) {
        return Ok(());
    }
    if state.flag(hardware) {
        osd.show(Notice::labelled(
            "airplane-mode",
            t!(crate::L10N, "media-keys-airplane-mode-hardware"),
        ));
        return Ok(());
    }
    let blocked = !state.flag(mode);
    RADIOS
        .proxy(session)
        .await?
        .set_property(mode, blocked)
        .await?;
    let (icon, label) = match (radio, blocked) {
        (Radio::All, true) => (
            "airplane-mode",
            t!(crate::L10N, "media-keys-airplane-mode-on"),
        ),
        (Radio::All, false) => (
            "network-wireless-signal-excellent",
            t!(crate::L10N, "media-keys-airplane-mode-off"),
        ),
        (Radio::Bluetooth, true) => (
            "bluetooth-disabled",
            t!(crate::L10N, "media-keys-bluetooth-off"),
        ),
        (Radio::Bluetooth, false) => (
            "bluetooth-active",
            t!(crate::L10N, "media-keys-bluetooth-on"),
        ),
    };
    osd.show(Notice::labelled(icon, label));
    Ok(())
}
