use std::env;
use std::io::ErrorKind;
use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use settings::{Locking, Watcher};
use wayland_client::backend::WaylandError;
use zbus::Connection;

use crate::locker::{Ended, Locker};
use crate::permissions::{self, Recordings, Shared};
use crate::prompts::Prompts;
use crate::requests::{self, Inbox, Request};
use crate::screensaver::{self, Shield};
use crate::service::idle;
use crate::usb::UsbProtection;
use crate::wayland::{Desk, Error, Watch};

const LOCKER: &str = "monument";
const PROMPT: &str = "prompt";
const BLANK_WHILE_LOCKED: Duration = Duration::from_secs(30);
const SHORTEST_DIM: Duration = Duration::from_secs(10);

pub(crate) struct Guard {
    visitor: Option<crate::service::kiosk::Visitor>,
    kiosk: bool,
    bus: Connection,
    system: Option<Connection>,
    usb: UsbProtection,
    shield: Arc<Shield>,
    inbox: Inbox,
    settings: Watcher,
    locking: Locking,
    desk: Desk,
    locker: Locker,
    locked: bool,
    dimmed: bool,
    displays_on: bool,
    sleep: Option<OwnedFd>,
    prompts: Prompts,
    lock_at: Option<Instant>,
    shared: Shared,
    recordings: Recordings,
}

#[derive(Default)]
struct Woke {
    requests: bool,
    settings: bool,
    progress: bool,
    exited: bool,
    prompted: bool,
}

impl Guard {
    pub(crate) fn start() -> Result<Self, Error> {
        let here = env::current_exe()?;
        let here = here.parent().expect("an executable lives in a folder");
        let (requests, inbox) = requests::channel()?;
        let shield = Arc::new(Shield::default());
        let shared = Shared::new(requests.clone(), shield.clone());
        let buses = crate::buses::serve(shared.clone(), here.join(PROMPT))?;
        let kiosk = crate::service::kiosk::kiosk();
        if !kiosk {
            crate::login::follow(requests)?;
        }
        let usb = UsbProtection::follow()?;
        let settings = Watcher::new()?;
        let locking = settings.locking();
        let mut desk = Desk::connect(shared.focus.clone())?;
        if !kiosk {
            desk.watch(Watch::Dim, dim_after(&locking));
            desk.watch(Watch::Blank, locking.idle);
        }
        Ok(Self {
            prompts: Prompts::new(
                here.join(PROMPT),
                buses.session.clone(),
                shared.on_screen.clone(),
            ),
            visitor: buses.visitor,
            kiosk,
            bus: buses.session,
            system: buses.system,
            usb,
            shield,
            inbox,
            settings,
            locking,
            desk,
            locker: Locker::new(here.join(LOCKER)),
            locked: false,
            dimmed: false,
            displays_on: true,
            sleep: None,
            lock_at: None,
            recordings: Recordings::new(shared.sharing.clone()),
            shared,
        })
    }

    pub(crate) fn run(mut self) -> Result<(), Error> {
        let mut woke = Woke::default();
        loop {
            let engaged = self.engaged();
            self.follow_locker(&woke)?;
            if woke.settings {
                self.reread_settings();
            }
            let heard = self.desk.heard()?;
            if let Some(visitor) = &self.visitor {
                visitor.update(heard.windows, heard.admin, heard.reset);
            }
            if let Some(locked) = heard.locked {
                self.locked = locked;
                self.usb.set(locked);
            }
            if let Some(on) = heard.displays_on {
                self.displays_on = on;
                if on && self.sleep.is_some() {
                    self.desk.set_displays(false);
                }
            }
            if heard.abandoned {
                self.locker.lock()?;
            }
            for (watch, idled) in heard.idled {
                match (watch, idled) {
                    (Watch::Dim, true) if !self.engaged() => self.dim(),
                    (Watch::Blank, true) => self.blank(),
                    (_, false) => self.brighten(),
                    _ => {}
                }
            }
            for request in &heard.cancelled {
                self.prompts.cancel(request);
            }
            for asked in heard.asked {
                if self.kiosk {
                    asked.request.deny();
                    asked.request.destroy();
                } else {
                    self.prompts.ask(asked)?;
                }
            }
            for (recording, app) in heard.recordings {
                self.recordings.started(&self.bus, recording, &app);
            }
            for recording in &heard.ended {
                self.recordings.ended(&self.bus, recording);
            }
            if woke.prompted {
                self.prompts.reap();
            }
            if self.lock_at.is_some_and(|at| at <= Instant::now()) {
                self.lock_at = None;
                self.lock()?;
            }
            if woke.requests {
                self.answer_requests()?;
            }
            self.locker.respawn_if_due()?;
            if !self.displays_on && !self.locker.starting() {
                self.sleep = None;
            }
            if self.engaged() != engaged {
                screensaver::announce(&self.bus, &self.shield, self.engaged());
                self.watch_blank();
            }
            woke = self.wait()?;
        }
    }

    fn engaged(&self) -> bool {
        self.locked || self.locker.engaged()
    }

    /// Locks the screen, unless a lock screen this guard didn't start holds
    /// it already.
    fn lock(&mut self) -> Result<(), Error> {
        if !self.locked || self.locker.engaged() {
            self.locker.lock()?;
        }
        Ok(())
    }

    fn wait(&mut self) -> Result<Woke, Error> {
        let wayland = self.desk.prepare()?;
        let watched = [
            Some(wayland.connection_fd()),
            Some(self.inbox.fd()),
            Some(self.settings.fd()),
            self.locker.progress_fd(),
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
        let [wayland_woke, requests, settings, progress, exited] =
            watched.map(|fd| fd.is_some() && fired.next() == Some(true));
        let prompted = fired.any(|woke| woke);
        if wayland_woke {
            match wayland.read() {
                Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {}
                read => {
                    read?;
                }
            }
        }
        Ok(Woke {
            requests,
            settings,
            progress,
            exited,
            prompted,
        })
    }

    fn follow_locker(&mut self, woke: &Woke) -> Result<(), Error> {
        if woke.progress && self.locker.hear_progress() {
            self.undim();
        }
        if woke.exited && matches!(self.locker.reap()?, Ended::Crashed) {
            eprintln!("guard: the lock screen stopped, so it's starting again");
        }
        Ok(())
    }

    fn reread_settings(&mut self) {
        self.settings.drain();
        let locking = self.settings.locking();
        if !self.kiosk && locking != self.locking {
            self.locking = locking;
            self.desk.watch(Watch::Dim, dim_after(&locking));
            self.watch_blank();
        }
        if let Some(system) = &self.system {
            permissions::location_settings_changed(system, &self.shared.location_level);
        }
    }

    fn watch_blank(&mut self) {
        let after = if self.engaged() {
            Some(BLANK_WHILE_LOCKED)
        } else {
            self.locking.idle
        };
        self.desk.watch(Watch::Blank, after);
    }

    fn answer_requests(&mut self) -> Result<(), Error> {
        for request in self.inbox.drain() {
            match request {
                Request::Lock if self.kiosk => {}
                Request::Lock => self.lock()?,
                Request::Sleeping(inhibitor) => {
                    self.sleep = inhibitor;
                    self.desk.set_displays(false);
                    if self.locking.enabled {
                        self.lock()?;
                    }
                }
                Request::Woke => {
                    self.sleep = None;
                    self.desk.set_displays(true);
                    self.watch_blank();
                }
                Request::StopRecording(key) => self.recordings.stop(key),
            }
        }
        Ok(())
    }

    fn dim(&mut self) {
        if !self.dimmed {
            self.dimmed = true;
            idle::announce(&self.bus, true);
        }
    }

    fn blank(&mut self) {
        self.desk.set_displays(false);
        if self.locking.enabled && !self.engaged() {
            self.lock_at = Some(Instant::now() + self.locking.grace);
        }
    }

    fn brighten(&mut self) {
        self.lock_at = None;
        if !self.engaged() {
            self.undim();
        }
    }

    fn undim(&mut self) {
        if self.dimmed {
            self.dimmed = false;
            idle::announce(&self.bus, false);
        }
    }
}

fn dim_after(locking: &Locking) -> Option<Duration> {
    locking
        .idle
        .map(|idle| idle / 2)
        .filter(|&dim| dim >= SHORTEST_DIM)
}
