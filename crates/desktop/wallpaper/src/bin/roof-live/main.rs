mod color;
mod conditions;
mod cuda;
mod frames;
mod pipeline;
mod placed;
mod still;

use std::collections::HashMap;
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gstreamer as gst;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use settings::{Snapshot, Watcher};
use wallpaper::{Desk, Fade, SHOW, ScreenChange, choice, wake};
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::wl_callback::{self, WlCallback};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};
use wayland_protocols::wp::color_representation::v1::client::wp_color_representation_manager_v1::WpColorRepresentationManagerV1;
use wayland_protocols::wp::linux_dmabuf::zv1::client::zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1;

use color::Stated;
use conditions::Conditions;
use frames::{Frame, Frames};
use pipeline::Player;

pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;

const NAMESPACE: &str = "live-wallpaper";
const RELEASE_AFTER: Duration = Duration::from_secs(10);
const LONGEST_STEP: Duration = Duration::from_millis(100);
const UNAVAILABLE: u8 = 69;

pub(crate) struct Live {
    pub(crate) desk: Desk,
    pub(crate) handle: QueueHandle<Live>,
    pub(crate) dmabuf: Option<ZwpLinuxDmabufV1>,
    pub(crate) modifiers: Vec<u64>,
    pub(crate) colors: WpColorRepresentationManagerV1,
    framed: Vec<u32>,
}

wallpaper::desk_dispatch!(Live);

impl Dispatch<WlCallback, u32> for Live {
    fn event(
        live: &mut Self,
        _: &WlCallback,
        event: wl_callback::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_callback::Event::Done { .. } = event {
            live.framed.push(*name);
        }
    }
}

#[derive(Default)]
struct Out {
    frame: Option<Frame>,
    color: Option<Stated>,
    alpha: Option<f64>,
    waiting: bool,
}

struct App {
    queue: EventQueue<Live>,
    live: Live,
    player: Player,
    frames: Frames,
    outs: HashMap<u32, Out>,
    current: Option<Frame>,
    next: Option<Frame>,
    position: gst::ClockTime,
    advanced: Instant,
    refreshed: Instant,
    last_seen: Instant,
    fade: Option<Fade>,
    leaving: Option<Instant>,
    conditions: Conditions,
    watcher: Watcher,
    snapshot: Snapshot,
    signals: OwnedFd,
    largest: Arc<Mutex<(u32, u32)>>,
}

fn signals() -> std::io::Result<OwnedFd> {
    unsafe {
        let mut set = std::mem::zeroed::<libc::sigset_t>();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
        let fd = libc::signalfd(-1, &set, libc::SFD_NONBLOCK | libc::SFD_CLOEXEC);
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(OwnedFd::from_raw_fd(fd))
    }
}

impl App {
    fn start(uri: &str) -> Result<Self, Error> {
        let signals = signals()?;
        let connection = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<Live>(&connection)?;
        let handle = queue.handle();
        let mut live = Live {
            desk: Desk::new(&globals, &handle)?,
            dmabuf: globals.bind(&handle, 3..=3, ()).ok(),
            colors: globals.bind(&handle, 1..=1, ())?,
            handle,
            modifiers: Vec::new(),
            framed: Vec::new(),
        };
        queue.roundtrip(&mut live)?;
        let largest = Arc::new(Mutex::new(largest(&live.desk)));
        let watcher = Watcher::new()?;
        Ok(Self {
            player: Player::new(uri, &live.modifiers, largest.clone())?,
            queue,
            live,
            frames: Frames::default(),
            outs: HashMap::new(),
            current: None,
            next: None,
            position: gst::ClockTime::ZERO,
            advanced: Instant::now(),
            refreshed: Instant::now(),
            last_seen: Instant::now(),
            fade: None,
            leaving: None,
            conditions: Conditions::follow()?,
            snapshot: watcher.snapshot(),
            watcher,
            signals,
            largest,
        })
    }

    fn allowed(&self) -> bool {
        self.conditions
            .allowed(self.snapshot.flag(choice::LIVE_ON_BATTERY, false))
    }

    fn release_at(&self) -> Option<Instant> {
        let idle = !self.allowed() || self.hidden();
        (idle && !self.player.released()).then(|| self.last_seen + RELEASE_AFTER)
    }

    fn playing(&self) -> bool {
        self.allowed() && self.leaving.is_none()
    }

    fn hidden(&self) -> bool {
        !self.outs.is_empty() && self.outs.values().all(|out| out.waiting)
    }

    fn next_frame_at(&self) -> Option<Instant> {
        let next = self.next.as_ref()?;
        if !self.playing() || self.hidden() {
            return None;
        }
        let early = next.time.saturating_sub(self.position);
        let due = self.advanced + Duration::from_nanos(early.nseconds());
        let refresh = Duration::from_secs(1000) / self.live.desk.fastest_refresh();
        let waits = due
            .saturating_duration_since(self.refreshed)
            .as_nanos()
            .div_ceil(refresh.as_nanos());
        Some(self.refreshed + refresh * waits as u32)
    }

    fn advance(&mut self) {
        let mut now = Instant::now();
        if self.hidden() {
            now = now.min(self.last_seen + LONGEST_STEP);
        }
        let step = now.saturating_duration_since(self.advanced);
        if self.playing() && self.current.is_some() {
            self.position += gst::ClockTime::from_nseconds(step.as_nanos() as u64);
        }
        self.advanced += step;
    }

    fn run(mut self) -> Result<(), Error> {
        loop {
            let [wayland, settings, player, power, signal] = self.wait()?;
            if signal {
                self.leave();
            }
            if self.leaving.is_some_and(|at| at <= Instant::now()) {
                return Ok(());
            }
            if player {
                self.player.heard()?;
            }
            if settings {
                self.watcher.drain();
                self.snapshot = self.watcher.snapshot();
                self.replace_all();
            }
            if power {
                self.conditions.drain();
                self.replace_all();
            }
            self.follow_screens();
            self.advance();
            if wayland {
                self.follow_frames()?;
            }
            if self.release_at().is_some_and(|at| at <= Instant::now()) {
                self.player.release()?;
            } else if self.allowed() {
                if self.current.is_none() {
                    self.player.resume()?;
                }
                if !self.player.released() {
                    self.pull()?;
                }
            }
            self.draw();
            self.frames.sweep();
        }
    }

    fn leave(&mut self) {
        let fade = match self.fade {
            Some(fade) => fade.from_here(0.0, SHOW),
            None => Fade::new(1.0, 0.0, SHOW),
        };
        self.leaving = Some(fade.ends());
        self.fade = Some(fade);
        self.replace_all();
    }

    fn replace_all(&mut self) {
        for out in self.outs.values_mut() {
            out.frame = None;
        }
    }

    fn follow_screens(&mut self) {
        for change in std::mem::take(&mut self.live.desk.changes) {
            match change {
                ScreenChange::Removed(name) => {
                    self.outs.remove(&name);
                }
                ScreenChange::Changed(name) => {
                    if self
                        .live
                        .desk
                        .screen(name)
                        .is_some_and(|screen| screen.layer.is_none())
                    {
                        self.outs.remove(&name);
                        if self.current.is_some() {
                            self.live.desk.open(name, NAMESPACE, &self.live.handle);
                        }
                    }
                    *self.largest.lock().expect("never poisoned") = largest(&self.live.desk);
                }
                ScreenChange::Configured(name) => {
                    let out = self.outs.entry(name).or_default();
                    out.frame = None;
                }
            }
        }
    }

    fn follow_frames(&mut self) -> Result<(), Error> {
        let framed = std::mem::take(&mut self.live.framed);
        if framed.is_empty() {
            return Ok(());
        }
        for name in framed {
            if let Some(out) = self.outs.get_mut(&name) {
                out.waiting = false;
            }
        }
        self.refreshed = Instant::now();
        self.last_seen = self.refreshed;
        self.advanced = self.refreshed;
        if self.playing() && self.player.released() {
            self.player.resume()?;
            self.position = gst::ClockTime::ZERO;
            self.next = None;
        }
        Ok(())
    }

    fn pull(&mut self) -> Result<(), Error> {
        loop {
            let frame = match self.next.take() {
                Some(frame) => frame,
                None => {
                    let Some(sample) = self.player.pull() else {
                        return Ok(());
                    };
                    let pool = self
                        .player
                        .pool
                        .lock()
                        .expect("never poisoned")
                        .pool
                        .clone();
                    self.frames.wrap(&self.live, sample, pool.as_ref())?
                }
            };
            if self.current.is_some() && frame.time > self.position {
                self.next = Some(frame);
                return Ok(());
            }
            if self.current.is_none() {
                self.fade = Some(Fade::new(0.0, 1.0, SHOW));
                let names: Vec<u32> = self
                    .live
                    .desk
                    .screens
                    .iter()
                    .map(|screen| screen.name)
                    .collect();
                for name in names {
                    self.live.desk.open(name, NAMESPACE, &self.live.handle);
                }
            }
            self.current = Some(frame);
        }
    }

    fn draw(&mut self) {
        let Some(current) = self.current.clone() else {
            return;
        };
        let now = Instant::now();
        let playing = self.playing();
        let fading = self.fade.is_some_and(|fade| !fade.done(now));
        let alpha = self.fade.map_or(1.0, |fade| fade.at(now));
        if self
            .fade
            .is_some_and(|fade| fade.done(now) && fade.target() >= 1.0)
        {
            self.fade = None;
        }
        for screen in &self.live.desk.screens {
            let Some(layer) = screen.layer.as_ref() else {
                continue;
            };
            let Some(size) = layer.size else {
                continue;
            };
            let out = self.outs.entry(screen.name).or_default();
            if out.waiting {
                continue;
            }
            let changed = out
                .frame
                .as_ref()
                .is_none_or(|shown| shown.time != current.time || shown.size != current.size);
            let fades = fading || out.alpha != Some(alpha);
            if !changed && !fades {
                continue;
            }
            if changed {
                self.frames.attach(&current, &layer.surface);
                out.color
                    .get_or_insert_with(|| Stated::new(&self.live, &layer.surface))
                    .follow(current.color);
                placed::place(layer, &current, size, &self.snapshot);
                out.frame = Some(current.clone());
            }
            if fades {
                layer.set_alpha(alpha);
                out.alpha = Some(alpha);
            }
            if playing || fading {
                layer.surface.frame(&self.live.handle, screen.name);
                out.waiting = true;
                self.last_seen = now;
            }
            layer.surface.commit();
        }
    }

    fn wait(&mut self) -> Result<[bool; 5], Error> {
        let guard = loop {
            self.queue.dispatch_pending(&mut self.live)?;
            self.queue.flush()?;
            if let Some(guard) = self.queue.prepare_read() {
                break guard;
            }
        };
        let mut fds = [
            guard.connection_fd(),
            self.watcher.fd(),
            self.player.fd(),
            self.conditions.fd(),
            self.signals.as_fd(),
        ]
        .map(|fd| PollFd::from_borrowed_fd(fd, PollFlags::IN));
        let now = Instant::now();
        let timeout = [self.release_at(), self.leaving, self.next_frame_at()]
            .into_iter()
            .flatten()
            .min()
            .map(|at| Timespec::try_from(at.saturating_duration_since(now)).expect("a short wait"));
        poll(&mut fds, timeout.as_ref())?;
        let fired = fds.map(|fd| !fd.revents().is_empty());
        if fired[0] {
            wake::read_events(guard)?;
        }
        if fired[4] {
            wake::drain(&self.signals);
        }
        self.queue.dispatch_pending(&mut self.live)?;
        Ok(fired)
    }
}

fn largest(desk: &Desk) -> (u32, u32) {
    desk.screens
        .iter()
        .map(|screen| screen.physical())
        .fold((1, 1), |(width, height), size| {
            (width.max(size.0), height.max(size.1))
        })
}

fn main() -> ExitCode {
    luft_dbus::panics::report();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let Err(error) = gst::init() {
        eprintln!("roof-live: {error}");
        return ExitCode::from(UNAVAILABLE);
    }
    let result = match arguments.as_slice() {
        [flag, uri, path] if flag == "--still" => still::extract(uri, Path::new(path)),
        [uri] => App::start(uri).and_then(App::run),
        _ => {
            eprintln!("Usage: roof-live URI\n       roof-live --still URI PATH");
            return ExitCode::FAILURE;
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("roof-live: {error}");
            ExitCode::FAILURE
        }
    }
}
