use std::time::Duration;

use wayland_client::backend::ReadEventsGuard;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::{self, ExtIdleNotificationV1},
    ext_idle_notifier_v1::ExtIdleNotifierV1,
};

pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;

#[derive(Default)]
struct Seen {
    idled: Option<bool>,
}

pub(crate) struct Idle {
    queue: EventQueue<Seen>,
    seen: Seen,
    notifier: ExtIdleNotifierV1,
    seat: wl_seat::WlSeat,
    notification: Option<ExtIdleNotificationV1>,
}

impl Idle {
    pub(crate) fn connect() -> Result<Self, Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<Seen>(&connection)?;
        let handle = queue.handle();
        Ok(Self {
            notifier: globals.bind(&handle, 1..=2, ())?,
            seat: globals.bind(&handle, 1..=9, ())?,
            queue,
            seen: Seen::default(),
            notification: None,
        })
    }

    pub(crate) fn watch(&mut self, after: Option<Duration>) {
        if let Some(previous) = self.notification.take() {
            previous.destroy();
        }
        self.notification = after.map(|after| {
            let milliseconds = u32::try_from(after.as_millis()).unwrap_or(u32::MAX);
            self.notifier
                .get_idle_notification(milliseconds, &self.seat, &self.queue.handle(), ())
        });
    }

    pub(crate) fn prepare(&mut self) -> Result<ReadEventsGuard, Error> {
        loop {
            self.queue.dispatch_pending(&mut self.seen)?;
            self.queue.flush()?;
            if let Some(guard) = self.queue.prepare_read() {
                return Ok(guard);
            }
        }
    }

    pub(crate) fn changed(&mut self) -> Result<Option<bool>, Error> {
        self.queue.dispatch_pending(&mut self.seen)?;
        Ok(self.seen.idled.take())
    }
}

impl Dispatch<ExtIdleNotificationV1, ()> for Seen {
    fn event(
        seen: &mut Self,
        _: &ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_idle_notification_v1::Event::Idled => seen.idled = Some(true),
            ext_idle_notification_v1::Event::Resumed => seen.idled = Some(false),
            _ => {}
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Seen {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Seen: ExtIdleNotifierV1);
delegate_noop!(Seen: ignore wl_seat::WlSeat);
