mod devices;
mod ending;
mod keyboard;
mod players;
mod power;
mod radios;

use std::mem::{self, Discriminant};
use std::sync::mpsc;
use std::thread;

use async_channel::Sender;
use status::{bus, screensaver};
use zbus::proxy::{Builder, CacheProperties};
use zbus::{Connection, Proxy};

use crate::lanes;
use crate::osd::desktop::launch::Launcher;
use crate::osd::notice::Osd;
pub(crate) use ending::Ending;
use keyboard::Keyboard;
pub(crate) use keyboard::KeyboardStep;
use players::Players;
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
) -> Result<Sender<Job>, adler::Error> {
    let (sender, received) = async_channel::unbounded();
    let (session, system) = zbus::block_on(async {
        Ok::<_, zbus::Error>((bus::session().await?, bus::system().await?))
    })?;
    zbus::block_on(super::sound::serve(&session, osd.clone(), sound))?;
    let worker = Worker {
        players: zbus::block_on(Players::follow())?,
        power: Power::follow(system.clone()),
        keyboard: Keyboard::default(),
        radios: Radios::default(),
        osd,
        launcher,
        session,
        system,
    };
    thread::Builder::new()
        .name("osd-system".into())
        .spawn(move || lanes::serve(worker, received))?;
    Ok(sender)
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
            Job::Player(key) => self.players.press(&self.osd, &key).await,
            Job::Keyboard(step) => {
                if let Err(error) = self.keyboard.step(&self.session, &self.osd, step).await {
                    eprintln!("shell: the keyboard backlight didn't change: {error}");
                }
            }
            Job::Dimmed(dimmed) => self.keyboard.dim(&self.session, dimmed).await,
            Job::RotationLock => devices::rotation_lock(&self.system, &self.osd).await,
            Job::NumLock(on) => {
                let key = "/org/gnome/desktop/peripherals/keyboard/numlock-state";
                if settings::Snapshot::current().flag(key, !on) != on
                    && let Err(error) = settings::change(
                        &self.session,
                        &settings::Changes::from([(key.into(), Some(on.into()))]),
                    )
                    .await
                {
                    eprintln!("shell: couldn't remember Num Lock: {error}");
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
            Job::Battery => devices::battery(&self.system, &self.osd).await,
            Job::Radios(radio) => self.radios.toggle(&self.session, &self.osd, radio).await,
            Job::Eject => devices::eject(&self.osd).await,
            Job::Launch(launcher) => self.launcher.open(&launcher),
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
