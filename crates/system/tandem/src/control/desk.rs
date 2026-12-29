use std::collections::HashMap;
use std::io;
use std::os::fd::OwnedFd;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use event_listener::Event;
use rustix::pipe::{PipeFlags, pipe_with};

use super::wayland::Tracker;

#[derive(Clone)]
pub(crate) struct Window {
    pub(crate) id: u64,
    pub(crate) identifier: String,
    pub(crate) app_id: String,
    pub(crate) title: String,
    pub(crate) pid: u32,
    pub(crate) activated: bool,
    pub(crate) independent: bool,
    pub(crate) away: bool,
    pub(crate) semantics: bool,
    pub(crate) paused: bool,
    pub(crate) sketch: Vec<i32>,
    pub(crate) pointed: Option<[i32; 4]>,
    pub(crate) frame: Option<(i32, i32)>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Output {
    pub(crate) pixels: (i32, i32),
    pub(crate) logical: (i32, i32),
}

impl Output {
    fn scale(&self) -> Option<f64> {
        let pixels = self.pixels.0.max(self.pixels.1);
        let logical = self.logical.0.max(self.logical.1);
        (pixels > 0 && logical > 0).then(|| f64::from(pixels) / f64::from(logical))
    }
}

#[derive(Default)]
pub(crate) struct Model {
    pub(crate) windows: Vec<Window>,
    pub(crate) outputs: HashMap<u32, Output>,
}

pub(crate) enum Order {
    Activate(u64),
    Observe(u32),
    Sees(Option<u64>),
    Color(u32),
    Caption(String, Option<[i32; 2]>),
    Handoff(u64, bool),
    Scope(String, bool),
    Inspect(u64, OwnedFd),
    Draw(u64, String, Vec<i32>, String),
    Mark(u64, [i32; 4]),
    Measure(async_channel::Sender<()>),
}

/// The windows Kestrel lists and the displays they show on, kept up to
/// date by a thread of their own.
pub(crate) struct Desk {
    accent: Mutex<u32>,
    model: Mutex<Model>,
    pub(crate) changed: Event,
    orders: Mutex<Vec<Order>>,
    wake: OwnedFd,
}

impl Desk {
    pub(crate) fn start() -> io::Result<Arc<Self>> {
        let (woken, wake) = pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK)?;
        let desk = Arc::new(Self {
            accent: Mutex::new(u32::MAX),
            model: Mutex::default(),
            changed: Event::new(),
            orders: Mutex::default(),
            wake,
        });
        let tracker = Tracker::connect(desk.clone(), woken).map_err(io::Error::other)?;
        thread::Builder::new()
            .name("tandem-wayland".into())
            .spawn(move || tracker.run())?;
        Ok(desk)
    }

    pub(crate) fn model(&self) -> MutexGuard<'_, Model> {
        self.model.lock().expect("never poisoned")
    }

    pub(crate) fn update(&self, change: impl FnOnce(&mut Model)) {
        change(&mut self.model());
        self.changed.notify(usize::MAX);
    }

    pub(crate) fn take_orders(&self) -> Vec<Order> {
        std::mem::take(&mut *self.orders.lock().expect("never poisoned"))
    }

    pub(super) fn order(&self, order: Order) {
        self.orders.lock().expect("never poisoned").push(order);
        let _ = rustix::io::write(&self.wake, &[1]);
    }

    pub(crate) fn scope(&self, unit: String, enabled: bool) {
        self.order(Order::Scope(unit, enabled))
    }
    pub(crate) fn handoff(&self, id: u64, away: bool) {
        self.order(Order::Handoff(id, away))
    }
    pub(crate) fn color(&self, rgb: u32) {
        let mut active = self.accent.lock().expect("never poisoned");
        if *active != rgb {
            *active = rgb;
            self.order(Order::Color(rgb));
        }
    }

    pub(crate) fn observe(&self, mode: u32) {
        if mode == 0 {
            *self.accent.lock().expect("never poisoned") = u32::MAX;
        }
        self.order(Order::Observe(mode));
    }

    pub(crate) fn activate(&self, id: u64) {
        self.order(Order::Activate(id));
    }

    /// Asks every window where it is and waits for the answers.
    pub(crate) async fn measure(&self) {
        let (answered, answer) = async_channel::bounded(1);
        self.order(Order::Measure(answered));
        let _ = answer.recv().await;
    }

    pub(crate) fn scale(&self) -> f64 {
        self.model()
            .outputs
            .values()
            .filter_map(Output::scale)
            .fold(1.0, f64::max)
    }
}
