use std::collections::HashMap;
use std::fs;
use std::process;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use kestrel_protocols::toplevel_control::client::kestrel_toplevel_control_manager_v1::KestrelToplevelControlManagerV1;
use kestrel_protocols::toplevel_control::client::kestrel_toplevel_control_v1::{
    self, KestrelToplevelControlV1,
};
use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};

pub(crate) type Listed = (u32, String, String, String, bool, bool);

const REMEMBER_CLOSED: Duration = Duration::from_secs(10);

pub(crate) struct Closed {
    pub(crate) app: String,
    pub(crate) name: String,
    unit: String,
    at: Instant,
}

#[derive(Default)]
struct Shared {
    listed: Vec<Listed>,
    closed: Vec<Closed>,
}

#[derive(Clone, Default)]
pub(crate) struct Windows(Arc<Mutex<Shared>>);

impl Windows {
    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.0.lock().expect("never poisoned")
    }

    pub(crate) fn listed(&self) -> Vec<Listed> {
        self.shared().listed.clone()
    }

    pub(crate) fn recently_closed(&self, unit: &str) -> Option<(String, String)> {
        self.shared()
            .closed
            .iter()
            .rev()
            .find(|closed| closed.unit == unit && closed.at.elapsed() < REMEMBER_CLOSED)
            .map(|closed| (closed.app.clone(), closed.name.clone()))
    }

    pub(crate) fn follow(
        &self,
        changed: impl Fn() + Send + 'static,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<Tracker>(&connection)?;
        let handle = queue.handle();
        let mut tracker = Tracker {
            windows: self.clone(),
            controls: globals.bind(&handle, 6..=6, ())?,
            _list: globals.bind(&handle, 1..=1, ())?,
            open: HashMap::new(),
            raised: 0,
        };
        thread::Builder::new()
            .name("notices-windows".into())
            .spawn(move || {
                loop {
                    if let Err(error) = queue.blocking_dispatch(&mut tracker) {
                        eprintln!("notices: the windows can't be followed: {error}");
                        process::exit(1);
                    }
                    if tracker.publish() {
                        changed();
                    }
                }
            })?;
        Ok(())
    }
}

#[derive(Default)]
struct Window {
    app: Option<(String, String)>,
    title: String,
    pid: u32,
    unit: String,
    activated: bool,
    fullscreen: bool,
    raised: u64,
    control: Option<KestrelToplevelControlV1>,
}

struct Tracker {
    windows: Windows,
    controls: KestrelToplevelControlManagerV1,
    _list: ExtForeignToplevelListV1,
    open: HashMap<ObjectId, Window>,
    raised: u64,
}

fn unit_of(pid: u32) -> String {
    let Ok(cgroup) = fs::read_to_string(format!("/proc/{pid}/cgroup")) else {
        return String::new();
    };
    let path: Vec<&str> = cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
        .unwrap_or_default()
        .split('/')
        .collect();
    let Some(manager) = path
        .iter()
        .position(|part| part.starts_with("user@") && part.ends_with(".service"))
    else {
        return String::new();
    };
    path[manager + 1..]
        .iter()
        .find(|part| !part.ends_with(".slice"))
        .map_or_else(String::new, |part| (*part).to_owned())
}

fn app_of(window: &Window) -> (String, String) {
    window
        .app
        .clone()
        .unwrap_or_else(|| (String::new(), window.title.clone()))
}

impl Tracker {
    fn publish(&mut self) -> bool {
        let mut listed: Vec<(&Window, Listed)> = self
            .open
            .values()
            .filter(|window| !window.unit.is_empty())
            .map(|window| {
                let (app, name) = app_of(window);
                (
                    window,
                    (
                        window.pid,
                        window.unit.clone(),
                        app,
                        name,
                        window.activated,
                        window.fullscreen,
                    ),
                )
            })
            .collect();
        listed.sort_by_key(|(window, _)| std::cmp::Reverse(window.raised));
        let listed: Vec<Listed> = listed.into_iter().map(|(_, listed)| listed).collect();
        let mut shared = self.windows.shared();
        if shared.listed == listed {
            return false;
        }
        shared.listed = listed;
        true
    }

    fn closed(&mut self, id: &ObjectId) {
        let Some(window) = self.open.remove(id) else {
            return;
        };
        if let Some(control) = window.control.as_ref() {
            control.destroy();
        }
        if window.unit.is_empty() {
            return;
        }
        let (app, name) = app_of(&window);
        let mut shared = self.windows.shared();
        shared
            .closed
            .retain(|closed| closed.at.elapsed() < REMEMBER_CLOSED);
        shared.closed.push(Closed {
            app,
            name,
            unit: window.unit,
            at: Instant::now(),
        });
    }
}

impl Dispatch<ExtForeignToplevelListV1, ()> for Tracker {
    fn event(
        tracker: &mut Self,
        _: &ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        _: &(),
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            let control = tracker
                .controls
                .get_control(&toplevel, handle, toplevel.id());
            tracker.open.insert(
                toplevel.id(),
                Window {
                    control: Some(control),
                    ..Window::default()
                },
            );
        }
    }

    event_created_child!(Tracker, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for Tracker {
    fn event(
        tracker: &mut Self,
        toplevel: &ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let id = toplevel.id();
        match event {
            ext_foreign_toplevel_handle_v1::Event::Closed => {
                tracker.closed(&id);
                toplevel.destroy();
            }
            ext_foreign_toplevel_handle_v1::Event::Title { title } => {
                if let Some(window) = tracker.open.get_mut(&id) {
                    window.title = title;
                }
            }
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                if let Some(window) = tracker.open.get_mut(&id) {
                    window.app = (!app_id.is_empty())
                        .then(|| {
                            adler_apps::find_app(&app_id)
                                .map(|found| (format!("{app_id}.desktop"), found.name))
                        })
                        .flatten();
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<KestrelToplevelControlV1, ObjectId> for Tracker {
    fn event(
        tracker: &mut Self,
        _: &KestrelToplevelControlV1,
        event: kestrel_toplevel_control_v1::Event,
        toplevel: &ObjectId,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let raised = tracker.raised + 1;
        let Some(window) = tracker.open.get_mut(toplevel) else {
            return;
        };
        match event {
            kestrel_toplevel_control_v1::Event::Process { pid } => {
                window.pid = pid;
                window.unit = unit_of(pid);
            }
            kestrel_toplevel_control_v1::Event::State { state } => {
                let state = state
                    .into_result()
                    .unwrap_or(kestrel_toplevel_control_v1::State::empty());
                let activated = state.contains(kestrel_toplevel_control_v1::State::Activated);
                if activated && !window.activated {
                    window.raised = raised;
                    tracker.raised = raised;
                }
                window.activated = activated;
                window.fullscreen = state.contains(kestrel_toplevel_control_v1::State::Fullscreen);
            }
            _ => {}
        }
    }
}

impl Dispatch<KestrelToplevelControlManagerV1, ()> for Tracker {
    fn event(
        _: &mut Self,
        _: &KestrelToplevelControlManagerV1,
        _: <KestrelToplevelControlManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Tracker {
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
