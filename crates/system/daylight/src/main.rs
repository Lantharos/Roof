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
use std::time::Duration;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use settings::Watcher;
use wayland_client::backend::WaylandError;
use zbus::Connection;
use zgvariant::Variant;

use config::Config;
use dark::DarkStyle;
use display::Warmth;
use inbox::{Inbox, Message, Messages};
use light::NightLight;
use service::{Service, Shown};

type Error = Box<dyn std::error::Error + Send + Sync>;

const MAX_WAIT: Duration = Duration::from_secs(3600);

struct Daylight {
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
    system::follow_resumes(system.clone(), messages.clone());
    let mut daylight = Daylight {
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
    daylight.update(false);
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
        ];
        let timeout = self
            .next_wake()
            .and_then(|delay| Timespec::try_from(delay.min(MAX_WAIT)).ok());
        poll(&mut fds, timeout.as_ref())?;
        let [wayland_woke, settings, inbox] = fds.map(|fd| !fd.revents().is_empty());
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
        if settings {
            self.settings.drain();
            self.reread_settings();
        }
        if inbox {
            for message in self.inbox.drain() {
                match message {
                    Message::Located(at) => self.remember(at),
                    Message::Resumed => {
                        smooth = false;
                        self.locate();
                    }
                    Message::Pause(paused) => self.light.pause(paused),
                }
            }
        }
        self.update(smooth);
        Ok(())
    }

    fn next_wake(&self) -> Option<Duration> {
        let now = luft_daylight::now();
        let light = self.light.next_wake(&self.config, &now);
        let dark = self
            .dark
            .next_wake(&self.config, &now, self.light.daylight.as_ref());
        match (light, dark) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    fn reread_settings(&mut self) {
        let next = Config::read(&self.settings.snapshot());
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

    fn update(&mut self, smooth: bool) {
        let now = luft_daylight::now();
        let temperature = self.light.update(&self.config, &now);
        if let Some(scheme) = self
            .dark
            .wanted(&self.config, &now, self.light.daylight.as_ref())
        {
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
    }
}
