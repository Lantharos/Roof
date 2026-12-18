mod audio;
mod awake;
mod bluetooth;
mod night_light;
mod power;
mod rotation;
mod wifi;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use serde_json::Value;
use zbus::Connection;

use audio::Sound;
use feeds::Notifier;
use feeds::bus::{Bus, watch, watch_on};

enum Command {
    Wifi(bool),
    Wired(String, bool),
    Vpn(String, bool),
    Browse(bool),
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
    joins: async_channel::Sender<(String, String)>,
    sound: Sender<Sound>,
}

impl Quick {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let browsing = Arc::new(AtomicBool::new(false));
        let watching = Arc::clone(&browsing);
        let (joins, requests) = async_channel::unbounded();
        watch("wifi", notifier.clone(), move |connection, notifier| {
            wifi::follow(connection, notifier, watching, requests)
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
        let (commands, received) = mpsc::channel();
        let publisher = notifier.clone();
        thread::Builder::new()
            .name("roof-quick".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(serve(publisher, browsing, received)) {
                    eprintln!("shell: quick settings stopped: {error}");
                }
            })?;
        Ok(Self {
            notifier,
            woken,
            commands,
            joins,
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
            "join" => return self.joins.try_send((text("path"), text("ssid"))).is_ok(),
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
        self.commands.send(command).is_ok()
    }
}

async fn serve(
    notifier: Notifier,
    browsing: Arc<AtomicBool>,
    commands: Receiver<Command>,
) -> zbus::Result<()> {
    let worker = Connection::system().await?;
    let session = Connection::session().await?;
    thread::Builder::new()
        .name("roof-quick-commands".into())
        .spawn(move || {
            let mut held: Option<OwnedFd> = None;
            for command in commands {
                zbus::block_on(run(
                    &worker, &session, &notifier, &browsing, &mut held, command,
                ));
            }
        })?;
    std::future::pending().await
}

async fn run(
    connection: &Connection,
    session: &Connection,
    notifier: &Notifier,
    browsing: &AtomicBool,
    held: &mut Option<OwnedFd>,
    command: Command,
) {
    match command {
        Command::Wifi(on) => wifi::set_enabled(connection, on).await,
        Command::Vpn(path, on) => {
            if let Err(error) = super::status::vpn::toggle(connection, &path, on).await {
                eprintln!("shell: VPN connection failed: {error}");
            }
        }
        Command::Wired(path, on) => {
            if let Err(error) = super::status::wired::set_connected(connection, &path, on).await {
                eprintln!("shell: wired connection failed: {error}");
            }
        }
        Command::Browse(on) => {
            browsing.store(on, Ordering::Relaxed);
            if on {
                wifi::scan(connection).await;
            }
            notifier.publish("wifi", wifi::snapshot(connection, on).await.to_string());
        }
        Command::Disconnect => wifi::disconnect(connection).await,
        Command::Bluetooth(on) => bluetooth::set_powered(connection, session, on).await,
        Command::Device(path, on) => bluetooth::link(connection, &path, on).await,
        Command::Profile(profile) => power::set_profile(connection, &profile).await,
        Command::Backlight(level) => power::set_backlight(session, level).await,
        Command::Awake(on) => {
            *held = if on {
                awake::inhibit(connection).await
            } else {
                None
            }
        }
        Command::PauseNightLight(paused) => night_light::pause(session, paused).await,
    }
}
