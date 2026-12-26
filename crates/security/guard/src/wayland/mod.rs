mod idle;
mod inhibit;
mod lock;
mod power;
mod recordings;
mod windows;

use std::sync::Arc;
use std::time::Duration;

use kestrel_protocols::display_power::client::kestrel_display_power_manager_v1::KestrelDisplayPowerManagerV1;
use kestrel_protocols::display_power::client::kestrel_display_power_v1::{
    KestrelDisplayPowerV1, Mode,
};
use kestrel_protocols::lock::client::kestrel_lock_manager_v1::KestrelLockManagerV1;
use kestrel_protocols::shortcuts::client::kestrel_shortcut_inhibit_prompter_v1::KestrelShortcutInhibitPrompterV1;
use kestrel_protocols::shortcuts::client::kestrel_shortcut_inhibit_request_v1::KestrelShortcutInhibitRequestV1;
use kestrel_protocols::window_recordings::client::{
    kestrel_window_recording_v1::KestrelWindowRecordingV1,
    kestrel_window_recordings_v1::KestrelWindowRecordingsV1,
};
use wayland_client::backend::ReadEventsGuard;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1;
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::ExtIdleNotificationV1, ext_idle_notifier_v1::ExtIdleNotifierV1,
};

use crate::permissions::Focus;
use windows::Windows;

pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;

pub(crate) struct Asked {
    pub(crate) request: KestrelShortcutInhibitRequestV1,
    pub(crate) app_id: String,
    pub(crate) title: String,
    pub(crate) pid: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Watch {
    Dim,
    Blank,
}

#[derive(Default)]
pub(crate) struct Heard {
    pub(crate) windows: isize,
    pub(crate) admin: bool,
    pub(crate) reset: bool,
    pub(crate) idled: Vec<(Watch, bool)>,
    pub(crate) locked: Option<bool>,
    pub(crate) abandoned: bool,
    pub(crate) asked: Vec<Asked>,
    pub(crate) cancelled: Vec<KestrelShortcutInhibitRequestV1>,
    pub(crate) recordings: Vec<(KestrelWindowRecordingV1, String)>,
    pub(crate) ended: Vec<KestrelWindowRecordingV1>,
}

pub(crate) struct Desk {
    queue: EventQueue<Heard>,
    heard: Heard,
    notifier: ExtIdleNotifierV1,
    seat: wl_seat::WlSeat,
    dim: Option<ExtIdleNotificationV1>,
    blank: Option<ExtIdleNotificationV1>,
    power: Option<KestrelDisplayPowerV1>,
    _prompter: Option<KestrelShortcutInhibitPrompterV1>,
    _lock: KestrelLockManagerV1,
    _windows: Option<ExtForeignToplevelListV1>,
    _recordings: Option<KestrelWindowRecordingsV1>,
}

impl Desk {
    pub(crate) fn connect(focus: Arc<Focus>) -> Result<Self, Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<Heard>(&connection)?;
        let handle = queue.handle();
        let windows = globals.bind(&handle, 6..=6, ()).ok().and_then(|controls| {
            globals
                .bind::<ExtForeignToplevelListV1, _, _>(&handle, 1..=1, Windows { focus, controls })
                .ok()
        });
        let power = globals
            .bind::<KestrelDisplayPowerManagerV1, _, _>(&handle, 1..=1, ())
            .ok()
            .map(|manager| manager.get_power(&handle, ()));
        let notifier = globals.bind(&handle, 1..=2, ())?;
        let seat = globals.bind(&handle, 1..=9, ())?;
        let prompter = globals.bind(&handle, 1..=1, ()).ok();
        let lock = globals.bind(&handle, 5..=5, ())?;
        let recordings = globals.bind(&handle, 1..=1, ()).ok();
        let mut heard = Heard::default();
        queue.roundtrip(&mut heard)?;
        Ok(Self {
            notifier,
            seat,
            _prompter: prompter,
            _lock: lock,
            _windows: windows,
            _recordings: recordings,
            queue,
            heard,
            dim: None,
            blank: None,
            power,
        })
    }

    pub(crate) fn watch(&mut self, watch: Watch, after: Option<Duration>) {
        let notification = after.map(|after| {
            let milliseconds = u32::try_from(after.as_millis()).unwrap_or(u32::MAX);
            self.notifier.get_idle_notification(
                milliseconds,
                &self.seat,
                &self.queue.handle(),
                watch,
            )
        });
        let slot = match watch {
            Watch::Dim => &mut self.dim,
            Watch::Blank => &mut self.blank,
        };
        if let Some(previous) = std::mem::replace(slot, notification) {
            previous.destroy();
        }
    }

    pub(crate) fn set_displays(&self, on: bool) {
        if let Some(power) = &self.power {
            power.set_mode(if on { Mode::On } else { Mode::Off });
        }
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
