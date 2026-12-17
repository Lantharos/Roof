use std::os::fd::AsFd;
use std::sync::{Arc, OnceLock};

use kestrel_protocols::toplevel_control::client::{
    kestrel_toplevel_control_manager_v1::KestrelToplevelControlManagerV1,
    kestrel_toplevel_control_v1::{self, KestrelToplevelControlV1, State},
};
use luft_identity::caller::{self, Caller};
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum, event_created_child};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};

use crate::permissions::{Focus, Window};
use crate::wayland::Heard;

pub(crate) struct Windows {
    pub(crate) focus: Arc<Focus>,
    pub(crate) controls: KestrelToplevelControlManagerV1,
}

struct Tracking {
    focus: Arc<Focus>,
    window: Arc<Window>,
    control: KestrelToplevelControlV1,
}

type Tracked = OnceLock<Tracking>;

fn sandbox_of(pid: u32) -> Option<String> {
    let pidfd = pidfd_open(Pid::from_raw(pid as i32)?, PidfdFlags::empty()).ok()?;
    match caller::sandboxed(pidfd.as_fd()) {
        Caller::App(app) => Some(app),
        _ => None,
    }
}

impl Dispatch<ExtForeignToplevelListV1, Windows> for Heard {
    fn event(
        heard: &mut Self,
        _: &ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        windows: &Windows,
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event else {
            return;
        };
        heard.windows += 1;
        let window = Arc::new(Window::default());
        let focus = windows.focus.clone();
        let control =
            windows
                .controls
                .get_control(&toplevel, handle, (focus.clone(), window.clone()));
        if let Some(tracked) = toplevel.data::<Tracked>() {
            let _ = tracked.set(Tracking {
                focus,
                window,
                control,
            });
        }
    }

    event_created_child!(Heard, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, Tracked::new()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, Tracked> for Heard {
    fn event(
        heard: &mut Self,
        toplevel: &ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        tracked: &Tracked,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(tracking) = tracked.get() else {
            return;
        };
        match event {
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => tracking.window.name(app_id),
            ext_foreign_toplevel_handle_v1::Event::Closed => {
                heard.windows -= 1;
                tracking.focus.activated(&tracking.window, false);
                tracking.control.destroy();
                toplevel.destroy();
            }
            _ => {}
        }
    }
}

impl Dispatch<KestrelToplevelControlV1, (Arc<Focus>, Arc<Window>)> for Heard {
    fn event(
        _: &mut Self,
        _: &KestrelToplevelControlV1,
        event: kestrel_toplevel_control_v1::Event,
        (focus, window): &(Arc<Focus>, Arc<Window>),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            kestrel_toplevel_control_v1::Event::Process { pid } => window.sandbox(sandbox_of(pid)),
            kestrel_toplevel_control_v1::Event::State { state } => {
                let active =
                    matches!(state, WEnum::Value(state) if state.contains(State::Activated));
                focus.activated(window, active);
            }
            _ => {}
        }
    }
}

impl Dispatch<KestrelToplevelControlManagerV1, ()> for Heard {
    fn event(
        _: &mut Self,
        _: &KestrelToplevelControlManagerV1,
        _: <KestrelToplevelControlManagerV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
