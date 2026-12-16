mod abandoned;
mod idle;
mod inhibit;

use std::time::Duration;

use kestrel_protocols::lock::client::kestrel_lock_manager_v1::KestrelLockManagerV1;
use kestrel_protocols::shortcuts::client::kestrel_shortcut_inhibit_prompter_v1::KestrelShortcutInhibitPrompterV1;
use kestrel_protocols::shortcuts::client::kestrel_shortcut_inhibit_request_v1::KestrelShortcutInhibitRequestV1;
use wayland_client::backend::ReadEventsGuard;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::ExtIdleNotificationV1, ext_idle_notifier_v1::ExtIdleNotifierV1,
};

pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;

pub(crate) struct Asked {
    pub(crate) request: KestrelShortcutInhibitRequestV1,
    pub(crate) app_id: String,
    pub(crate) title: String,
    pub(crate) pid: u32,
}

#[derive(Default)]
pub(crate) struct Heard {
    pub(crate) idled: Option<bool>,
    pub(crate) abandoned: bool,
    pub(crate) asked: Vec<Asked>,
    pub(crate) cancelled: Vec<KestrelShortcutInhibitRequestV1>,
}

pub(crate) struct Desk {
    queue: EventQueue<Heard>,
    heard: Heard,
    notifier: ExtIdleNotifierV1,
    seat: wl_seat::WlSeat,
    notification: Option<ExtIdleNotificationV1>,
    _prompter: Option<KestrelShortcutInhibitPrompterV1>,
    _lock: KestrelLockManagerV1,
}

impl Desk {
    pub(crate) fn connect() -> Result<Self, Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<Heard>(&connection)?;
        let handle = queue.handle();
        Ok(Self {
            notifier: globals.bind(&handle, 1..=2, ())?,
            seat: globals.bind(&handle, 1..=9, ())?,
            _prompter: globals.bind(&handle, 1..=1, ()).ok(),
            _lock: globals.bind(&handle, 2..=2, ())?,
            queue,
            heard: Heard::default(),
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
            self.queue.dispatch_pending(&mut self.heard)?;
            self.queue.flush()?;
            if let Some(guard) = self.queue.prepare_read() {
                return Ok(guard);
            }
        }
    }

    pub(crate) fn heard(&mut self) -> Result<Heard, Error> {
        self.queue.dispatch_pending(&mut self.heard)?;
        Ok(std::mem::take(&mut self.heard))
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Heard {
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

delegate_noop!(Heard: ExtIdleNotifierV1);
delegate_noop!(Heard: ignore wl_seat::WlSeat);
