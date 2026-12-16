use kestrel_protocols::color::client::kestrel_color_manager_v1::KestrelColorManagerV1;
use wayland_client::backend::ReadEventsGuard;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};

use crate::Error;

const SMOOTH_MS: u32 = 5000;
const UNNOTICEABLE: f64 = 10.0;

struct Heard;

pub(crate) struct Warmth {
    queue: EventQueue<Heard>,
    manager: KestrelColorManagerV1,
    sent: Option<u32>,
}

impl Warmth {
    pub(crate) fn connect() -> Result<Self, Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<Heard>(&connection)?;
        let manager = globals.bind(&queue.handle(), 1..=1, ())?;
        Ok(Self {
            queue,
            manager,
            sent: None,
        })
    }

    pub(crate) fn set(&mut self, kelvin: f64, smooth: bool) {
        let rounded = kelvin.round() as u32;
        if self.sent == Some(rounded) {
            return;
        }
        let noticeable = self
            .sent
            .is_some_and(|sent| (f64::from(sent) - kelvin).abs() >= UNNOTICEABLE);
        let duration = if smooth && noticeable { SMOOTH_MS } else { 0 };
        self.manager.set_temperature(rounded, duration);
        self.sent = Some(rounded);
    }

    pub(crate) fn prepare(&mut self) -> Result<ReadEventsGuard, Error> {
        loop {
            self.queue.dispatch_pending(&mut Heard)?;
            self.queue.flush()?;
            if let Some(guard) = self.queue.prepare_read() {
                return Ok(guard);
            }
        }
    }

    pub(crate) fn dispatch(&mut self) -> Result<(), Error> {
        self.queue.dispatch_pending(&mut Heard)?;
        Ok(())
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Heard {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Heard: ignore KestrelColorManagerV1);
