use std::fs::OpenOptions;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::time::{Duration, Instant};

use roof_i18n::t;

use crate::notice::{Notice, Osd};

const DEVICE: &str = "/dev/rfkill";
const EVENT: usize = 8;
const ALL: u8 = 0;
const BLUETOOTH: u8 = 2;
const REMOVED: u8 = 1;
const CHANGE_ALL: u8 = 3;
const DEBOUNCE: Duration = Duration::from_secs(1);

#[derive(Clone, Copy)]
pub(crate) enum Radio {
    All,
    Bluetooth,
}

#[derive(Default)]
pub(super) struct Radios {
    pressed: Option<Instant>,
}

struct Switch {
    kind: u8,
    soft: bool,
    hard: bool,
}

impl Radios {
    pub(super) fn toggle(&mut self, osd: &Osd, radio: Radio) {
        if self.pressed.is_some_and(|at| at.elapsed() < DEBOUNCE) {
            return;
        }
        self.pressed = Some(Instant::now());
        if let Err(error) = toggle(osd, radio) {
            eprintln!("roof-osd: the radios didn't change: {error}");
        }
    }
}

fn toggle(osd: &Osd, radio: Radio) -> std::io::Result<()> {
    let mut device = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32)
        .open(DEVICE)?;
    let switches = read(&mut device)?;
    let kind = match radio {
        Radio::All => ALL,
        Radio::Bluetooth => BLUETOOTH,
    };
    let relevant: Vec<&Switch> = switches
        .iter()
        .map(|(_, switch)| switch)
        .filter(|switch| kind == ALL || switch.kind == kind)
        .collect();
    if relevant.is_empty() {
        return Ok(());
    }
    if relevant.iter().all(|switch| switch.hard) {
        osd.show(Notice::labelled(
            "airplane-mode",
            t!(crate::L10N, "media-keys-airplane-mode-hardware"),
        ));
        return Ok(());
    }
    let blocked = !relevant.iter().all(|switch| switch.soft);
    device.write_all(&[0, 0, 0, 0, kind, CHANGE_ALL, u8::from(blocked), 0])?;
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

fn read(device: &mut std::fs::File) -> std::io::Result<Vec<(u32, Switch)>> {
    let mut switches: Vec<(u32, Switch)> = Vec::new();
    let mut event = [0u8; 64];
    loop {
        let read = match device.read(&mut event) {
            Ok(read) => read,
            Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(switches),
            Err(error) => return Err(error),
        };
        if read < EVENT {
            return Ok(switches);
        }
        let index = u32::from_ne_bytes([event[0], event[1], event[2], event[3]]);
        switches.retain(|(known, _)| *known != index);
        if event[5] != REMOVED {
            switches.push((
                index,
                Switch {
                    kind: event[4],
                    soft: event[6] != 0,
                    hard: event[7] != 0,
                },
            ));
        }
    }
}
