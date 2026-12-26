use std::collections::BTreeSet;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::PathBuf;
use std::thread;

use adler::{Feed, Update};
use feeds::Notifier;
use rustix::event::{PollFd, PollFlags, poll};
use serde_json::json;
use udev::{Device, Enumerator, EventType, MonitorBuilder};

const HUB: &str = "09";

/// The USB devices and memory cards plugged in, without hubs and what's built
/// into the computer.
pub(crate) struct Plugged {
    notifier: Notifier,
    woken: OwnedFd,
}

impl Plugged {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let publishing = notifier.clone();
        thread::Builder::new()
            .name("shell-plugged".into())
            .spawn(move || {
                if let Err(error) = follow(&publishing) {
                    eprintln!("shell: devices plugged in aren't followed: {error}");
                }
            })?;
        Ok(Self { notifier, woken })
    }
}

impl Feed for Plugged {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }
}

fn follow(notifier: &Notifier) -> std::io::Result<()> {
    let monitor = MonitorBuilder::new()?
        .match_subsystem_devtype("usb", "usb_device")?
        .match_subsystem("mmc")?
        .listen()?;
    let mut listed = Enumerator::new()?;
    listed.match_subsystem("usb")?;
    listed.match_subsystem("mmc")?;
    let mut plugged: BTreeSet<PathBuf> = listed
        .scan_devices()?
        .filter(removable)
        .map(|device| device.syspath().to_owned())
        .collect();
    loop {
        notifier.publish("plugged", json!(plugged).to_string());
        poll(&mut [PollFd::new(&monitor, PollFlags::IN)], None)?;
        for event in monitor.iter() {
            match event.event_type() {
                EventType::Add if removable(&event) => {
                    plugged.insert(event.syspath().to_owned());
                }
                EventType::Remove => {
                    plugged.remove(event.syspath());
                }
                _ => {}
            }
        }
    }
}

fn removable(device: &Device) -> bool {
    let is = |name: &str, value: &str| device.attribute_value(name).is_some_and(|v| v == value);
    device
        .subsystem()
        .is_some_and(|subsystem| subsystem == "mmc")
        || device.devtype().is_some_and(|kind| kind == "usb_device")
            && !is("bDeviceClass", HUB)
            && !is("removable", "fixed")
}
