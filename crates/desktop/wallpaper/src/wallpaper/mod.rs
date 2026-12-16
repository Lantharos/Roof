mod buffers;
mod draw;
mod live;
mod login;
mod pictures;
mod shown;
mod shuffle;
mod stills;

use std::collections::HashMap;
use std::env;
use std::os::fd::{AsFd, OwnedFd};
use std::rc::Rc;
use std::time::{Duration, Instant};

use ::wallpaper::{Desk, Mode, ScreenChange, wake};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use settings::{Snapshot, Watcher};
use wayland_client::globals::registry_queue_init;
use wayland_client::{Connection, EventQueue, QueueHandle};
use zbus::Connection as Bus;
use zgvariant::Variant;

use buffers::Buffer;
use draw::Drawing;
use live::Player;
use login::Login;
use shown::Shown;
use shuffle::Shuffle;
use stills::Stills;

pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;

const PLAYER: &str = "roof-live";
const NAMESPACE: &str = "wallpaper";

pub(crate) struct Wall {
    pub(crate) desk: Desk,
    pub(crate) handle: QueueHandle<Wall>,
    shown: HashMap<u32, Shown>,
    retired: Vec<Rc<Buffer>>,
}

::wallpaper::desk_dispatch!(Wall);

pub(crate) struct App {
    queue: EventQueue<Wall>,
    wall: Wall,
    watcher: Watcher,
    snapshot: Snapshot,
    bus: Bus,
    drawing: Drawing,
    appearance: crate::appearance::Appearance,
    player: Player,
    stills: Stills,
    shuffle: Shuffle,
    login: Login,
    wakeups: OwnedFd,
    lives: [String; 2],
    pictures: [String; 2],
}

struct Woke {
    settings: bool,
    drawn: bool,
}

impl App {
    pub(crate) fn start() -> Result<Self, Error> {
        let here = env::current_exe()?;
        let player = here
            .parent()
            .expect("an executable lives in a folder")
            .join(PLAYER);
        let connection = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<Wall>(&connection)?;
        let handle = queue.handle();
        let wall = Wall {
            desk: Desk::new(&globals, &handle)?,
            handle,
            shown: HashMap::new(),
            retired: Vec::new(),
        };
        let watcher = Watcher::new()?;
        let snapshot = watcher.snapshot();
        let mut app = Self {
            queue,
            wall,
            bus: zbus::block_on(Bus::session())?,
            drawing: Drawing::new()?,
            appearance: crate::appearance::Appearance::start()?,
            player: Player::new(player.clone()),
            stills: Stills::new(player),
            shuffle: Shuffle::new(&snapshot),
            login: Login::new(),
            wakeups: shuffle::follow_wakeups()?,
            lives: Mode::ALL.map(|mode| mode.live(&snapshot)),
            pictures: Mode::ALL.map(|mode| mode.picture(&snapshot)),
            snapshot,
            watcher,
        };
        let mut changes = HashMap::new();
        for mode in Mode::ALL {
            app.show_still(mode, &mut changes)?;
        }
        app.write(changes);
        Ok(app)
    }

    pub(crate) fn run(mut self) -> Result<(), Error> {
        loop {
            let woke = self.wait()?;
            if woke.settings {
                self.watcher.drain();
                self.snapshot = self.watcher.snapshot();
                self.appearance.update(&self.snapshot);
            }
            self.player.reap();
            let extracted = self.stills.reap();
            let mut changes = HashMap::new();
            if woke.settings || !extracted.is_empty() {
                self.follow_settings(&extracted, &mut changes)?;
            }
            self.follow_screens();
            if woke.drawn {
                self.drawing
                    .finish(&mut self.wall, &self.snapshot, &mut self.appearance);
            }
            self.drawing.want(&mut self.wall, &self.snapshot);
            if self
                .shuffle
                .due(&self.snapshot)
                .is_some_and(|due| due <= shuffle::now())
            {
                changes.extend(self.shuffle.pick(&self.snapshot));
            }
            self.write(changes);
            self.login.send_if_due();
            self.player.restart_if_due()?;
            self.wall.sweep();
        }
    }

    fn follow_screens(&mut self) {
        for change in std::mem::take(&mut self.wall.desk.changes) {
            match change {
                ScreenChange::Removed(name) => self.wall.forget(name),
                ScreenChange::Changed(name) => {
                    if self
                        .wall
                        .desk
                        .screen(name)
                        .is_some_and(|screen| screen.layer.is_none())
                    {
                        self.wall.forget(name);
                        self.wall.desk.open(name, NAMESPACE, &self.wall.handle);
                    }
                }
                ScreenChange::Configured(_) => {}
            }
        }
    }

    fn follow_settings(
        &mut self,
        extracted: &[String],
        changes: &mut HashMap<&'static str, Option<Variant<'static>>>,
    ) -> Result<(), Error> {
        for (index, mode) in Mode::ALL.into_iter().enumerate() {
            let live = mode.live(&self.snapshot);
            let picture = mode.picture(&self.snapshot);
            if picture != self.pictures[index]
                && !live.is_empty()
                && picture != self.stills.uri_of(&live)
            {
                changes.insert(mode.live_key(), Some(Variant::from("")));
            } else if live != self.lives[index] || extracted.contains(&live) {
                self.show_still(mode, changes)?;
            }
            self.lives[index] = live;
            self.pictures[index] = picture;
        }
        self.player
            .play(&Mode::current(&self.snapshot).live(&self.snapshot))?;
        self.shuffle.follow(&self.snapshot);
        self.login.follow(&self.snapshot);
        Ok(())
    }

    fn show_still(
        &mut self,
        mode: Mode,
        changes: &mut HashMap<&'static str, Option<Variant<'static>>>,
    ) -> Result<(), Error> {
        let live = mode.live(&self.snapshot);
        if live.is_empty() || !self.stills.ready(&live)? {
            return Ok(());
        }
        let lives: Vec<String> = Mode::ALL
            .map(|mode| mode.live(&self.snapshot))
            .into_iter()
            .filter(|live| !live.is_empty())
            .collect();
        self.stills.keep(&lives);
        let still = self.stills.uri_of(&live);
        if mode.picture(&self.snapshot) != still {
            changes.insert(mode.picture_key(), Some(Variant::from(still)));
        }
        Ok(())
    }

    fn write(&self, changes: HashMap<&'static str, Option<Variant<'static>>>) {
        if changes.is_empty() {
            return;
        }
        if let Err(error) = zbus::block_on(settings::change(
            &self.bus,
            &changes
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v))
                .collect(),
        )) {
            eprintln!("wallpaper: settings weren't saved: {error}");
        }
    }

    fn wait(&mut self) -> Result<Woke, Error> {
        let guard = loop {
            self.queue.dispatch_pending(&mut self.wall)?;
            self.queue.flush()?;
            if let Some(guard) = self.queue.prepare_read() {
                break guard;
            }
        };
        let mut fds: Vec<PollFd> = [
            guard.connection_fd(),
            self.watcher.fd(),
            self.drawing.fd(),
            self.wakeups.as_fd(),
        ]
        .into_iter()
        .chain(self.player.fds())
        .chain(self.stills.fds())
        .map(|fd| PollFd::from_borrowed_fd(fd, PollFlags::IN))
        .collect();
        let now = Instant::now();
        let shuffle_in = self
            .shuffle
            .due(&self.snapshot)
            .map(|due| Duration::from_secs(u64::try_from(due - shuffle::now()).unwrap_or(0)));
        let timeout = [self.player.due(), self.login.due()]
            .into_iter()
            .flatten()
            .map(|due| due.saturating_duration_since(now))
            .chain(shuffle_in)
            .min()
            .map(|wait| {
                Timespec::try_from(wait).unwrap_or(Timespec {
                    tv_sec: i64::MAX,
                    tv_nsec: 0,
                })
            });
        poll(&mut fds, timeout.as_ref())?;
        let fired: Vec<bool> = fds.iter().map(|fd| !fd.revents().is_empty()).collect();
        drop(fds);
        if fired[0] {
            wake::read_events(guard)?;
        }
        if fired[3] {
            wake::drain(&self.wakeups);
        }
        self.queue.dispatch_pending(&mut self.wall)?;
        Ok(Woke {
            settings: fired[1],
            drawn: fired[2],
        })
    }
}
