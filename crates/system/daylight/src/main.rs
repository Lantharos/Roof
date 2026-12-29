mod clock;
mod config;
mod dark;
mod display;
mod inbox;
mod light;
mod schedule;
mod service;
mod system;

use std::collections::HashMap;
use std::io::ErrorKind;

use rustix::event::{PollFd, PollFlags, poll};
use settings::Watcher;
use wayland_client::backend::WaylandError;
use zbus::Connection;
use zgvariant::Variant;

use clock::Clock;
use config::Config;
use dark::DarkStyle;
use display::Warmth;
use inbox::{Inbox, Message, Messages};
use light::NightLight;
use service::{Service, Shown};

type Error = Box<dyn std::error::Error + Send + Sync>;

struct Daylight {
    clock: Clock,
    settings: Watcher,
    config: Config,
    light: NightLight,
    dark: DarkStyle,
    warmth: Warmth,
    service: Service,
    session: Connection,
    system: Connection,
    messages: Messages,
    inbox: Inbox,
}

fn main() -> Result<(), Error> {
    luft_dbus::panics::report();
    let settings = Watcher::new()?;
    let config = Config::read(&settings.snapshot());
    let (messages, inbox) = inbox::channel()?;
    let session = zbus::block_on(Connection::session())?;
    let system = zbus::block_on(Connection::system())?;
    let shown = Shown {
        active: false,
        temperature: schedule::NEUTRAL as u32,
        paused: false,
        sunrise: -1.0,
        sunset: -1.0,
    };
    let service = zbus::block_on(Service::serve(&session, shown, messages.clone()))?;
    system::follow_clock(system.clone(), messages.clone());
    let mut daylight = Daylight {
        clock: Clock::new()?,
        settings,
        config,
        light: NightLight::default(),
        dark: DarkStyle::default(),
        warmth: Warmth::connect()?,
        service,
        session,
        system,
        messages,
        inbox,
    };
    daylight.locate();
    daylight.update(false)?;
    loop {
        daylight.wait()?;
    }
}

impl Daylight {
    fn wait(&mut self) -> Result<(), Error> {
        let wayland = self.warmth.prepare()?;
        let mut fds = [
            PollFd::from_borrowed_fd(wayland.connection_fd(), PollFlags::IN),
            PollFd::from_borrowed_fd(self.settings.fd(), PollFlags::IN),
            PollFd::from_borrowed_fd(self.inbox.fd(), PollFlags::IN),
            PollFd::from_borrowed_fd(self.clock.fd(), PollFlags::IN),
        ];
        poll(&mut fds, None)?;
        let [wayland_woke, settings, inbox, clock] = fds.map(|fd| !fd.revents().is_empty());
        if wayland_woke {
            match wayland.read() {
                Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {}
                read => {
                    read?;
                }
            }
            self.warmth.dispatch()?;
        } else {
            drop(wayland);
        }
        let mut smooth = true;
        if clock {
            smooth = !self.clock.jumped()?;
        }
        let changed = settings && self.reread_settings();
        if !clock && !inbox && !changed {
            return Ok(());
        }
        if inbox {
            for message in self.inbox.drain() {
                match message {
                    Message::Located(at) => self.remember(at),
                    Message::Resumed => {
                        smooth = false;
                        self.locate();
                    }
                    Message::TimeZoneChanged => self.dark.restart(),
                    Message::Pause(paused) => self.light.pause(paused),
                }
            }
        }
        self.update(smooth)
    }

    fn reread_settings(&mut self) -> bool {
        self.settings.drain();
        let next = Config::read(&self.settings.snapshot());
        if next == self.config {
            return false;
        }
        if next.dark_changed(&self.config) {
            self.dark.restart();
        }
        let asked_again = next.location != self.config.location
            || next.enabled != self.config.enabled
            || next.automatic != self.config.automatic
            || next.dark != self.config.dark;
        self.config = next;
        if asked_again {
            self.locate();
        }
        true
    }

    fn locate(&self) {
        if self.config.wants_location() {
            system::locate(self.system.clone(), self.messages.clone());
        }
    }

    fn remember(&self, at: luft_daylight::Coordinates) {
        self.write(
            config::COORDINATES,
            Variant::from((at.latitude, at.longitude)),
        );
    }

    fn write(&self, key: &str, value: Variant<'static>) {
        let changes = HashMap::from([(key.to_owned(), Some(value))]);
        if let Err(error) = zbus::block_on(settings::change(&self.session, &changes)) {
            eprintln!("daylight: {key} wasn't saved: {error}");
        }
    }

    fn update(&mut self, smooth: bool) -> Result<(), Error> {
        let now = luft_daylight::now();
        let temperature = self.light.update(&self.config, &now);
        let (scheme, dark) = self
            .dark
            .update(&self.config, &now, self.light.daylight.as_ref());
        let light = self.light.next_wake(&self.config, &now);
        self.clock.arm(&now, light.into_iter().chain(dark))?;
        if let Some(scheme) = scheme {
            self.write(config::COLOR_SCHEME, Variant::from(scheme));
        }
        self.warmth.set(temperature, smooth);
        let shown = Shown {
            active: self.light.active,
            temperature: temperature.round() as u32,
            paused: self.light.paused_at.is_some(),
            sunrise: self.light.sun().map_or(-1.0, |sun| sun.sunrise),
            sunset: self.light.sun().map_or(-1.0, |sun| sun.sunset),
        };
        if let Err(error) = zbus::block_on(self.service.show(shown)) {
            eprintln!("daylight: the night light state wasn't announced: {error}");
        }
        Ok(())
    }
}
