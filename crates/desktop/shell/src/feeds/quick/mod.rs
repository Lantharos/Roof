mod audio;
mod bluetooth;
mod night_light;
mod power;
mod rotation;
mod wifi;

use std::cell::Cell;
use std::mem::{self, Discriminant};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;

use adler::{Feed, Update};
use async_channel::Sender;
use i18n::t;
use serde_json::Value;
use zbus::Connection;

use crate::awake;
use crate::lanes::{self, Worker};
use audio::Sound;
use feeds::Notifier;
use feeds::bus::{Bus, watch, watch_on};

enum Command {
    Wifi(bool),
    Wired(String, bool),
    Vpn(String, bool),
    Browse(bool),
    Join(String, String),
    Disconnect,
    Bluetooth(bool),
    Device(String, bool),
    Profile(String),
    Backlight(i32),
    Awake(bool),
    PauseNightLight(bool),
}

pub(crate) struct Quick {
    notifier: Notifier,
    woken: OwnedFd,
    commands: Sender<Command>,
    sound: mpsc::Sender<Sound>,
}

impl Quick {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let browsing = Arc::new(AtomicBool::new(false));
        let watching = Arc::clone(&browsing);
        watch("wifi", notifier.clone(), move |connection, notifier| {
            wifi::follow(connection, notifier, watching)
        });
        watch("rotation", notifier.clone(), rotation::follow);
        watch("bluez", notifier.clone(), bluetooth::follow);
        watch("profiles", notifier.clone(), power::follow_profiles);
        watch_on(
            Bus::Session,
            "keyboard",
            notifier.clone(),
            power::follow_backlight,
        );
        watch_on(
            Bus::Session,
            "night light",
            notifier.clone(),
            night_light::follow,
        );
        let (commands, received) = async_channel::unbounded();
        let publisher = notifier.clone();
        thread::Builder::new()
            .name("roof-quick".into())
            .spawn(
                move || match zbus::block_on(Changes::connect(publisher, browsing)) {
                    Ok(changes) => lanes::serve(changes, received),
                    Err(error) => eprintln!("shell: quick settings stopped: {error}"),
                },
            )?;
        Ok(Self {
            notifier,
            woken,
            commands,
            sound: audio::start(),
        })
    }
}

impl Feed for Quick {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "quick" {
            return false;
        }
        let Ok(request) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let text = |key: &str| request[key].as_str().unwrap_or_default().to_owned();
        let on = request["on"].as_bool().unwrap_or(false);
        let input = request["input"].as_bool().unwrap_or(false);
        let command = match request["action"].as_str().unwrap_or_default() {
            "wifi" => Command::Wifi(on),
            "vpn" => Command::Vpn(text("path"), on),
            "wired" => Command::Wired(text("path"), on),
            "browse" => Command::Browse(on),
            "join" => Command::Join(text("path"), text("ssid")),
            "disconnect" => Command::Disconnect,
            "bluetooth" => Command::Bluetooth(on),
            "device" => Command::Device(text("path"), on),
            "profile" => Command::Profile(text("profile")),
            "backlight" => Command::Backlight(request["level"].as_i64().unwrap_or(0) as i32),
            "awake" => Command::Awake(on),
            "night-light-pause" => Command::PauseNightLight(on),
            "volume" => {
                return self
                    .sound
                    .send(Sound::Volume {
                        input,
                        name: text("name"),
                        percent: request["percent"].as_f64().unwrap_or(0.0),
                    })
                    .is_ok();
            }
            "mute" => {
                return self
                    .sound
                    .send(Sound::Mute {
                        input,
                        name: text("name"),
                        muted: on,
                    })
                    .is_ok();
            }
            "default" => {
                return self
                    .sound
                    .send(Sound::Default {
                        input,
                        name: text("name"),
                    })
                    .is_ok();
            }
            _ => return false,
        };
        self.commands.try_send(command).is_ok()
    }
}

struct Changes {
    system: Connection,
    session: Connection,
    notifier: Notifier,
    browsing: Arc<AtomicBool>,
    awake: Cell<Option<u32>>,
}

impl Changes {
    async fn connect(notifier: Notifier, browsing: Arc<AtomicBool>) -> zbus::Result<Self> {
        Ok(Self {
            system: Connection::system().await?,
            session: Connection::session().await?,
            notifier,
            browsing,
            awake: Cell::default(),
        })
    }

    async fn keep_awake(&self, on: bool) -> zbus::Result<()> {
        match (on, self.awake.get()) {
            (true, None) => {
                let reason = t!(crate::L10N, "quick-settings-awake-reason");
                let flags = awake::IDLE | awake::SUSPEND;
                let cookie = awake::inhibit(&self.session, reason, flags).await?;
                self.awake.set(Some(cookie));
                Ok(())
            }
            (false, Some(cookie)) => {
                self.awake.set(None);
                awake::release(&self.session, cookie).await
            }
            _ => Ok(()),
        }
    }
}

impl Worker for Changes {
    type Job = Command;
    type Lane = (Discriminant<Command>, String, bool);

    /// Disconnecting a device doesn't wait for its connecting, as it's how that is given up.
    fn lane(command: &Command) -> Self::Lane {
        let (item, connecting) = match command {
            Command::Join(path, _) | Command::Vpn(path, _) | Command::Wired(path, _) => {
                (path.clone(), false)
            }
            Command::Device(path, on) => (path.clone(), *on),
            _ => (String::new(), false),
        };
        (mem::discriminant(command), item, connecting)
    }

    fn replaces(_: &Command, _: &Command) -> bool {
        true
    }

    async fn run(&self, command: Command) {
        let (system, session) = (&self.system, &self.session);
        match command {
            Command::Wifi(on) => wifi::set_enabled(system, on).await,
            Command::Vpn(path, on) => {
                if let Err(error) = super::status::vpn::toggle(system, &path, on).await {
                    eprintln!("shell: VPN connection failed: {error}");
                }
            }
            Command::Wired(path, on) => {
                if let Err(error) = super::status::wired::set_connected(system, &path, on).await {
                    eprintln!("shell: wired connection failed: {error}");
                }
            }
            Command::Browse(on) => {
                self.browsing.store(on, Ordering::Relaxed);
                if on {
                    wifi::scan(system).await;
                }
                let state = wifi::snapshot(system, on).await;
                self.notifier.publish("wifi", state.to_string());
            }
            Command::Join(path, ssid) => {
                if let Err(error) = wifi::join(system, &path, &ssid).await {
                    eprintln!("shell: Wi-Fi activation failed: {error}");
                }
            }
            Command::Disconnect => wifi::disconnect(system).await,
            Command::Bluetooth(on) => bluetooth::set_powered(system, session, on).await,
            Command::Device(path, on) => bluetooth::link(system, &path, on).await,
            Command::Profile(profile) => power::set_profile(system, &profile).await,
            Command::Backlight(level) => power::set_backlight(session, level).await,
            Command::Awake(on) => {
                if let Err(error) = self.keep_awake(on).await {
                    eprintln!("shell: the computer isn't kept awake: {error}");
                }
            }
            Command::PauseNightLight(paused) => night_light::pause(session, paused).await,
        }
    }
}
