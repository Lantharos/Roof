use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use futures_lite::StreamExt;
use roof_status::bus::{changes, property};
use roof_wallpaper::wake;
use rustix::pipe::{PipeFlags, pipe_with};
use zbus::Connection;

const UPOWER: &str = "org.freedesktop.UPower";
const UPOWER_PATH: &str = "/org/freedesktop/UPower";
const PROFILES: &str = "org.freedesktop.UPower.PowerProfiles";
const PROFILES_PATH: &str = "/org/freedesktop/UPower/PowerProfiles";

#[derive(Default)]
struct Power {
    on_battery: AtomicBool,
    saving: AtomicBool,
}

pub(crate) struct Conditions {
    power: Arc<Power>,
    woken: OwnedFd,
}

impl Conditions {
    pub(crate) fn follow() -> std::io::Result<Self> {
        let (woken, wake) = pipe_with(PipeFlags::NONBLOCK | PipeFlags::CLOEXEC)?;
        let (power, wake) = (Arc::new(Power::default()), Arc::new(wake));
        for (sender, path) in [(UPOWER, UPOWER_PATH), (PROFILES, PROFILES_PATH)] {
            let (power, wake) = (power.clone(), wake.clone());
            std::thread::Builder::new()
                .name("roof-live-power".into())
                .spawn(move || {
                    if let Err(error) = zbus::block_on(async {
                        let connection = Connection::system().await?;
                        watch(&connection, sender, path, &power, &wake).await
                    }) {
                        eprintln!("roof-live: {sender} can't be followed: {error}");
                    }
                })?;
        }
        Ok(Self { power, woken })
    }

    pub(crate) fn fd(&self) -> BorrowedFd<'_> {
        self.woken.as_fd()
    }

    pub(crate) fn drain(&self) {
        wake::drain(&self.woken);
    }

    pub(crate) fn allowed(&self, on_battery_too: bool) -> bool {
        (on_battery_too || !self.power.on_battery.load(Ordering::Relaxed))
            && !self.power.saving.load(Ordering::Relaxed)
    }
}

async fn watch(
    connection: &Connection,
    sender: &'static str,
    path: &'static str,
    power: &Power,
    wake: &OwnedFd,
) -> zbus::Result<()> {
    let mut stream = changes(connection, sender).await?;
    loop {
        if sender == UPOWER {
            let on_battery = property::<bool>(connection, sender, path, UPOWER, "OnBattery").await;
            power
                .on_battery
                .store(on_battery.unwrap_or(false), Ordering::Relaxed);
        } else {
            let profile =
                property::<String>(connection, sender, path, PROFILES, "ActiveProfile").await;
            power
                .saving
                .store(profile.as_deref() == Some("power-saver"), Ordering::Relaxed);
        }
        let _ = rustix::io::write(wake, &[1]);
        while let Some(message) = stream.next().await {
            if message?
                .header()
                .path()
                .is_some_and(|changed| changed.as_str() == path)
            {
                break;
            }
        }
    }
}
