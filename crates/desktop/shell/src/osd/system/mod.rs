mod devices;
mod ending;
mod keyboard;
mod power;
mod radios;

use std::mem::{self, Discriminant};
use std::sync::mpsc;

use async_channel::Sender;
use status::{bus, screensaver};
use zbus::proxy::{Builder, CacheProperties};
use zbus::{Connection, Proxy};
use zgvariant::Variant;

use crate::feeds::Players;
use crate::lanes;
use crate::osd::desktop::accessibility::Adjust;
use crate::osd::desktop::devices::touchpad;
use crate::osd::desktop::launch::Launcher;
use crate::osd::notice::{Notice, Osd};
pub(crate) use ending::Ending;
use keyboard::Keyboard;
pub(crate) use keyboard::KeyboardStep;
use power::Power;
pub(crate) use power::Sleep;
pub(crate) use radios::Radio;
use radios::Radios;

pub(crate) enum Job {
    Player(String),
    Keyboard(KeyboardStep),
    Dimmed(bool),
    RotationLock,
    NumLock(bool),
    Adjust(Adjust),
    Touchpad(Option<bool>),
    Battery,
    Radios(Radio),
    Eject,
    Launch(String),
    Lock,
    PowerButton,
    Sleep(Sleep),
    End(Ending),
}

struct Worker {
    osd: Osd,
    launcher: Launcher,
    session: Connection,
    system: Connection,
    players: Players,
    keyboard: Keyboard,
    radios: Radios,
    power: Power,
}

pub(crate) fn start(
    osd: Osd,
    launcher: Launcher,
    sound: mpsc::Sender<super::Sound>,
    players: Players,
) -> Sender<Job> {
    let (sender, received) = async_channel::unbounded();
    let sounds = osd.clone();
    bus::run("apps can't play sounds", move || {
        super::sound::serve(sounds, sound)
    });
    bus::run("the hardware keys stopped", async move || {
        let worker = Worker {
            players,
            power: Power::follow(),
            keyboard: Keyboard::default(),
            radios: Radios::default(),
            osd,
            launcher,
            session: bus::session().await?,
            system: bus::system().await?,
        };
        lanes::serve(worker, received).await;
        zbus::Result::Ok(())
    });
    sender
}

impl lanes::Worker for Worker {
    type Job = Job;
    type Lane = Discriminant<Job>;

    fn lane(job: &Job) -> Self::Lane {
        match job {
            Job::Dimmed(_) => mem::discriminant(&Job::Keyboard(KeyboardStep::Toggle)),
            job => mem::discriminant(job),
        }
    }

    fn replaces(_: &Job, _: &Job) -> bool {
        false
    }

    async fn run(&self, job: Job) {
        match job {
            Job::Player(key) => {
                if !self.players.press(&self.session, &key).await {
                    self.osd.show(Notice::icon("action-unavailable"));
                }
            }
            Job::Keyboard(step) => {
                if let Err(error) = self.keyboard.step(&self.session, &self.osd, step).await {
                    eprintln!("shell: the keyboard backlight didn't change: {error}");
                }
            }
            Job::Dimmed(dimmed) => self.keyboard.dim(&self.session, dimmed).await,
            Job::RotationLock => {
                devices::rotation_lock(&self.session, &self.system, &self.osd).await
            }
            Job::NumLock(on) => {
                let key = "/org/gnome/desktop/peripherals/keyboard/numlock-state";
                if settings::Snapshot::current().flag(key, !on) != on {
                    store(&self.session, key, Some(on.into())).await;
                }
                if let Err(error) = self
                    .system
                    .call_method(
                        Some("com.lantharos.Greeter1"),
                        "/com/lantharos/Greeter1",
                        Some("com.lantharos.Greeter1"),
                        "SetNumLock",
                        &on,
                    )
                    .await
                {
                    eprintln!("shell: couldn't share Num Lock with the login screen: {error}");
                }
            }
            Job::Adjust(adjust) => {
                let (key, value) = adjust.change();
                store(&self.session, key, value).await;
            }
            Job::Touchpad(enabled) => touchpad(&self.session, &self.osd, enabled).await,
            Job::Battery => devices::battery(&self.system, &self.osd).await,
            Job::Radios(radio) => self.radios.toggle(&self.session, &self.osd, radio).await,
            Job::Eject => devices::eject(&self.osd).await,
            Job::Launch(name) => {
                let launcher = self.launcher.clone();
                blocking::unblock(move || launcher.open(&name)).await;
            }
            Job::Lock => {
                if let Err(error) = screensaver::lock(&self.session).await {
                    eprintln!("shell: the screen didn't lock: {error}");
                }
            }
            Job::PowerButton => {
                self.power
                    .button(&self.system, &self.session, &self.osd)
                    .await
            }
            Job::Sleep(sleep) => {
                self.power
                    .sleep_or_ask(&self.system, &self.session, &self.osd, sleep)
                    .await
            }
            Job::End(ending) => ending::ask(&self.session, ending).await,
        }
    }
}

pub(crate) async fn store(session: &Connection, key: &str, value: Option<Variant<'static>>) {
    let changes = settings::Changes::from([(key.to_owned(), value)]);
    if let Err(error) = settings::change(session, &changes).await {
        eprintln!("shell: the setting didn't change: {error}");
    }
}

async fn uncached<'a>(
    connection: &Connection,
    destination: &'a str,
    path: &'a str,
    interface: &'a str,
) -> zbus::Result<Proxy<'a>> {
    Builder::new(connection)
        .destination(destination)
        .path(path)
        .interface(interface)
        .cache_properties(CacheProperties::No)
        .build()
        .await
}
