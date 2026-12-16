use std::env;
use std::sync::Arc;
use std::time::Instant;

use roof_settings::{Locking, Watcher};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use zbus::Connection;

use crate::dimmer::Dimmer;
use crate::locker::{Ended, Locker};
use crate::prompts::Prompts;
use crate::requests::{self, Inbox, Request};
use crate::screensaver::{self, Shield};
use crate::service::idle;
use crate::usb::UsbProtection;
use crate::wayland::{Desk, Error};

const LOCKER: &str = "roof-lock";
const DIMMER: &str = "roof-dim";
const PROMPT: &str = "roof-prompt";
const SESSION: &str = "roof-session";

pub(crate) struct Guard {
    bus: Connection,
    _system: Option<Connection>,
    usb: UsbProtection,
    shield: Arc<Shield>,
    inbox: Inbox,
    settings: Watcher,
    locking: Locking,
    desk: Desk,
    locker: Locker,
    dimmer: Dimmer,
    farewell: Dimmer,
    prompts: Prompts,
    lock_at: Option<Instant>,
}

struct Woke {
    requests: bool,
    settings: bool,
    ready: bool,
    exited: bool,
    prompted: bool,
}

impl Guard {
    pub(crate) fn start() -> Result<Self, Error> {
        let here = env::current_exe()?;
        let here = here.parent().expect("an executable lives in a folder");
        let (requests, inbox) = requests::channel()?;
        let shield = Arc::new(Shield::default());
        let buses = crate::buses::serve(
            requests.clone(),
            shield.clone(),
            here.join(PROMPT),
            here.join(SESSION),
        )?;
        crate::farewell::follow(buses.session.clone(), requests.clone())?;
        crate::login::follow(requests)?;
        let usb = UsbProtection::follow()?;
        usb.set(false);
        let settings = Watcher::new()?;
        let locking = settings.locking();
        let mut desk = Desk::connect()?;
        desk.watch(locking.idle);
        Ok(Self {
            prompts: Prompts::new(here.join(PROMPT), buses.session.clone()),
            bus: buses.session,
            _system: buses.system,
            usb,
            shield,
            inbox,
            settings,
            locking,
            desk,
            locker: Locker::new(here.join(LOCKER)),
            dimmer: Dimmer::new(here.join(DIMMER), &[]),
            farewell: Dimmer::new(here.join(DIMMER), &["farewell"]),
            lock_at: None,
        })
    }

    pub(crate) fn run(mut self) -> Result<(), Error> {
        loop {
            let woke = self.wait()?;
            let engaged = self.locker.engaged();
            self.follow_locker(&woke)?;
            if woke.settings {
                self.reread_settings();
            }
            let heard = self.desk.heard()?;
            if heard.abandoned {
                self.locker.lock(false)?;
            }
            match heard.idled {
                Some(true) if !self.locker.engaged() => self.dim()?,
                Some(false) => self.brighten()?,
                _ => {}
            }
            for request in &heard.cancelled {
                self.prompts.cancel(request);
            }
            for asked in heard.asked {
                self.prompts.ask(asked)?;
            }
            if woke.prompted {
                self.prompts.reap();
            }
            if self.lock_at.is_some_and(|at| at <= Instant::now()) {
                self.lock_at = None;
                self.locker.lock(true)?;
            }
            if woke.requests {
                self.answer_requests()?;
            }
            self.locker.respawn_if_due()?;
            if self.locker.engaged() != engaged {
                screensaver::announce(&self.bus, &self.shield, self.locker.engaged());
                self.usb.set(self.locker.engaged());
            }
        }
    }

    fn wait(&mut self) -> Result<Woke, Error> {
        let wayland = self.desk.prepare()?;
        let watched = [
            Some(wayland.connection_fd()),
            Some(self.inbox.fd()),
            Some(self.settings.fd()),
            self.locker.ready_fd(),
            self.locker.exited_fd(),
        ];
        let mut fds: Vec<PollFd> = watched
            .iter()
            .flatten()
            .copied()
            .chain(self.prompts.exited_fds())
            .map(|fd| PollFd::from_borrowed_fd(fd, PollFlags::IN))
            .collect();
        let lock_in = self
            .lock_at
            .map(|at| at.saturating_duration_since(Instant::now()));
        let timeout = [self.locker.respawn_in(), lock_in]
            .into_iter()
            .flatten()
            .min()
            .map(|wait| Timespec::try_from(wait).expect("a short wait"));
        poll(&mut fds, timeout.as_ref())?;
        let mut fired = fds.iter().map(|fd| !fd.revents().is_empty());
        let [wayland_woke, requests, settings, ready, exited] =
            watched.map(|fd| fd.is_some() && fired.next() == Some(true));
        let prompted = fired.any(|woke| woke);
        if wayland_woke {
            wayland.read()?;
        }
        Ok(Woke {
            requests,
            settings,
            ready,
            exited,
            prompted,
        })
    }

    fn follow_locker(&mut self, woke: &Woke) -> Result<(), Error> {
        if woke.ready && self.locker.hear_ready() {
            self.undim()?;
        }
        if woke.exited && matches!(self.locker.reap()?, Ended::Crashed) {
            eprintln!("roof-guard: the lock screen stopped, so it's starting again");
        }
        Ok(())
    }

    fn reread_settings(&mut self) {
        self.settings.drain();
        let locking = self.settings.locking();
        if locking != self.locking {
            self.locking = locking;
            self.desk.watch(locking.idle);
        }
    }

    fn answer_requests(&mut self) -> Result<(), Error> {
        for request in self.inbox.drain() {
            match request {
                Request::Lock => self.locker.lock(false)?,
                Request::Sleeping(inhibitor) if self.locking.enabled => {
                    self.locker.lock(false)?;
                    if let Some(inhibitor) = inhibitor {
                        self.locker.hold_sleep_until_locked(inhibitor);
                    }
                }
                Request::Sleeping(_) => {}
                Request::Farewell(true) => {
                    self.farewell.start()?;
                }
                Request::Farewell(false) => {
                    self.farewell.stop()?;
                }
            }
        }
        Ok(())
    }

    fn dim(&mut self) -> Result<(), Error> {
        if self.dimmer.start()? {
            idle::announce(&self.bus, true);
        }
        if self.locking.enabled {
            self.lock_at = Some(Instant::now() + self.locking.grace);
        }
        Ok(())
    }

    fn brighten(&mut self) -> Result<(), Error> {
        self.lock_at = None;
        if !self.locker.engaged() {
            self.undim()?;
        }
        Ok(())
    }

    fn undim(&mut self) -> Result<(), Error> {
        if self.dimmer.stop()? {
            idle::announce(&self.bus, false);
        }
        Ok(())
    }
}
