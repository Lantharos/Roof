use std::collections::HashMap;
use std::io;
use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use kestrel_protocols::toplevel_control::client::{
    kestrel_toplevel_control_manager_v1::KestrelToplevelControlManagerV1,
    kestrel_toplevel_control_v1::{self, KestrelToplevelControlV1, State},
};
use rustix::event::{PollFd, PollFlags, poll};
use wayland_client::backend::WaylandError;
use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_callback::{self, WlCallback};
use wayland_client::protocol::wl_output::{self, WlOutput};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, event_created_child,
};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1,
    zxdg_output_v1::{self, ZxdgOutputV1},
};

use super::desk::{Desk, Order, Output, Window};

type Error = Box<dyn std::error::Error + Send + Sync>;

const OUTPUT: &str = "wl_output";
const CONTROL_VERSION: u32 = 18;

static NEXT: AtomicU64 = AtomicU64::new(1);

struct Tracked {
    handle: ExtForeignToplevelHandleV1,
    control: KestrelToplevelControlV1,
}

pub(crate) struct Heard {
    desk: Arc<Desk>,
    tracked: HashMap<u64, Tracked>,
    controls: KestrelToplevelControlManagerV1,
    xdg_outputs: ZxdgOutputManagerV1,
}

pub(crate) struct Tracker {
    connection: Connection,
    queue: EventQueue<Heard>,
    heard: Heard,
    woken: OwnedFd,
}

fn bind_output(globals: &GlobalList, heard: &Heard, queue: &QueueHandle<Heard>, name: u32) {
    let output: WlOutput = globals.registry().bind(name, 4, queue, name);
    heard.xdg_outputs.get_xdg_output(&output, queue, name);
}

impl Tracker {
    pub(crate) fn connect(desk: Arc<Desk>, woken: OwnedFd) -> Result<Self, Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<Heard>(&connection)?;
        let handle = queue.handle();
        let mut heard = Heard {
            desk,
            tracked: HashMap::new(),
            controls: globals.bind(&handle, CONTROL_VERSION..=CONTROL_VERSION, ())?,
            xdg_outputs: globals.bind(&handle, 3..=3, ())?,
        };
        globals.bind::<ExtForeignToplevelListV1, _, _>(&handle, 1..=1, ())?;
        globals.contents().with_list(|listed| {
            for global in listed.iter().filter(|global| global.interface == OUTPUT) {
                bind_output(&globals, &heard, &handle, global.name);
            }
        });
        queue.roundtrip(&mut heard)?;
        Ok(Self {
            connection,
            queue,
            heard,
            woken,
        })
    }

    pub(crate) fn run(mut self) {
        if let Err(error) = self.serve() {
            eprintln!("tandem: Kestrel's windows can't be followed: {error}");
            std::process::exit(1);
        }
    }

    fn serve(&mut self) -> Result<(), Error> {
        loop {
            self.queue.dispatch_pending(&mut self.heard)?;
            self.queue.flush()?;
            let Some(guard) = self.queue.prepare_read() else {
                continue;
            };
            let backend = self.connection.backend();
            let display = backend.poll_fd();
            let mut watched = [
                PollFd::new(&display, PollFlags::IN),
                PollFd::new(&self.woken, PollFlags::IN),
            ];
            poll(&mut watched, None)?;
            let (displayed, woken) = (watched[0].revents(), watched[1].revents());
            if !displayed.is_empty() {
                match guard.read() {
                    Err(WaylandError::Io(error)) if error.kind() == io::ErrorKind::WouldBlock => {}
                    read => {
                        read?;
                    }
                }
            }
            if !woken.is_empty() {
                let mut drained = [0; 64];
                while rustix::io::read(&self.woken, &mut drained).is_ok_and(|read| read > 0) {}
                self.obey();
            }
        }
    }

    fn obey(&mut self) {
        let handle = self.queue.handle();
        for order in self.heard.desk.take_orders() {
            match order {
                Order::Observe(mode) => self.heard.controls.observe(mode),
                Order::Sees(None) => self.heard.controls.agent_activity(),
                Order::Sees(Some(id)) => {
                    if let Some(tracked) = self.heard.tracked.get(&id) {
                        tracked.control.agent_activity();
                    }
                }
                Order::Color(rgb) => self.heard.controls.agent_color(rgb),
                Order::Caption(text, at) => {
                    let [x, y] = at.unwrap_or_default();
                    self.heard
                        .controls
                        .caption(u32::from(at.is_some()), x, y, text)
                }
                Order::Scope(unit, enabled) => {
                    self.heard.controls.agent_scope(unit, u32::from(enabled))
                }
                Order::Handoff(id, away) => {
                    if let Some(tracked) = self.heard.tracked.get(&id) {
                        tracked.control.handoff(u32::from(away))
                    }
                }
                Order::Inspect(id, reply) => {
                    use std::os::fd::AsFd;
                    if let Some(tracked) = self.heard.tracked.get(&id) {
                        tracked.control.inspect(reply.as_fd())
                    }
                }
                Order::Draw(id, kind, points, text) => {
                    if let Some(tracked) = self.heard.tracked.get(&id) {
                        tracked.control.draw(
                            kind,
                            points.into_iter().flat_map(i32::to_ne_bytes).collect(),
                            text,
                        );
                    }
                }
                Order::Mark(id, [x, y, w, h]) => {
                    if let Some(tracked) = self.heard.tracked.get(&id) {
                        tracked.control.mark(x, y, w, h)
                    }
                }
                Order::Activate(id) => {
                    if let Some(tracked) = self.heard.tracked.get(&id) {
                        tracked.control.activate();
                    }
                }
                Order::Measure(answered) => {
                    for tracked in self.heard.tracked.values() {
                        tracked.control.get_geometry();
                    }
                    self.connection.display().sync(&handle, answered);
                }
            }
        }
    }
}

impl Heard {
    fn edit(&self, id: u64, change: impl FnOnce(&mut Window)) {
        self.desk.update(|model| {
            if let Some(window) = model.windows.iter_mut().find(|window| window.id == id) {
                change(window);
            }
        });
    }

    fn edit_output(&self, name: u32, change: impl FnOnce(&mut Output)) {
        self.desk
            .update(|model| change(model.outputs.entry(name).or_default()));
    }
}

impl Dispatch<ExtForeignToplevelListV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        _: &ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        _: &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event else {
            return;
        };
        let Some(&id) = toplevel.data::<u64>() else {
            return;
        };
        let control = heard.controls.get_control(&toplevel, queue, id);
        heard.tracked.insert(
            id,
            Tracked {
                handle: toplevel,
                control,
            },
        );
    }

    event_created_child!(Heard, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, next_id()),
    ]);
}

fn next_id() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Dispatch<ExtForeignToplevelHandleV1, u64> for Heard {
    fn event(
        heard: &mut Self,
        _: &ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        &id: &u64,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_foreign_toplevel_handle_v1::Event::Identifier { identifier } => {
                heard.desk.update(|model| {
                    model.windows.insert(
                        0,
                        Window {
                            id,
                            identifier,
                            app_id: String::new(),
                            title: String::new(),
                            pid: 0,
                            activated: false,
                            independent: false,
                            away: false,
                            semantics: false,
                            paused: false,
                            sketch: Vec::new(),
                            pointed: None,
                            frame: None,
                        },
                    );
                });
            }
            ext_foreign_toplevel_handle_v1::Event::Title { title } => {
                heard.edit(id, |window| window.title = title);
            }
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                heard.edit(id, |window| window.app_id = app_id);
            }
            ext_foreign_toplevel_handle_v1::Event::Closed => {
                heard
                    .desk
                    .update(|model| model.windows.retain(|window| window.id != id));
                if let Some(tracked) = heard.tracked.remove(&id) {
                    tracked.control.destroy();
                    tracked.handle.destroy();
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<KestrelToplevelControlV1, u64> for Heard {
    fn event(
        heard: &mut Self,
        _: &KestrelToplevelControlV1,
        event: kestrel_toplevel_control_v1::Event,
        &id: &u64,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            kestrel_toplevel_control_v1::Event::Process { pid } => {
                heard.edit(id, |window| window.pid = pid);
            }
            kestrel_toplevel_control_v1::Event::State {
                state: WEnum::Value(flags),
            } => {
                heard.edit(id, |window| {
                    window.activated = flags.contains(State::Activated);
                    window.independent = flags.contains(State::TandemSeat);
                    window.semantics = flags.contains(State::Semantics);
                    window.away = flags.contains(State::TandemWorkspace);
                    window.paused = flags.contains(State::TandemPaused);
                });
            }
            kestrel_toplevel_control_v1::Event::Sketch { points } => {
                heard.edit(id, |window| {
                    window.sketch = points
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|v| i32::from_ne_bytes(*v))
                        .collect()
                });
            }
            kestrel_toplevel_control_v1::Event::Pointed {
                x,
                y,
                width,
                height,
            } => {
                heard.edit(id, |window| window.pointed = Some([x, y, width, height]));
            }
            kestrel_toplevel_control_v1::Event::Geometry { width, height, .. } => {
                heard.edit(id, |window| window.frame = Some((width, height)));
            }
            _ => {}
        }
    }
}

impl Dispatch<WlOutput, u32> for Heard {
    fn event(
        heard: &mut Self,
        _: &WlOutput,
        event: wl_output::Event,
        &name: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Mode {
            flags: WEnum::Value(flags),
            width,
            height,
            ..
        } = event
            && flags.contains(wl_output::Mode::Current)
        {
            heard.edit_output(name, |output| output.pixels = (width, height));
        }
    }
}

impl Dispatch<ZxdgOutputV1, u32> for Heard {
    fn event(
        heard: &mut Self,
        _: &ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        &name: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zxdg_output_v1::Event::LogicalSize { width, height } = event {
            heard.edit_output(name, |output| output.logical = (width, height));
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Heard {
    fn event(
        heard: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global {
                name, interface, ..
            } if interface == OUTPUT => {
                let output: WlOutput = registry.bind(name, 4, queue, name);
                heard.xdg_outputs.get_xdg_output(&output, queue, name);
            }
            wl_registry::Event::GlobalRemove { name } => {
                heard.desk.update(|model| {
                    model.outputs.remove(&name);
                });
            }
            _ => {}
        }
    }
}

impl Dispatch<WlCallback, async_channel::Sender<()>> for Heard {
    fn event(
        _: &mut Self,
        _: &WlCallback,
        _: wl_callback::Event,
        answered: &async_channel::Sender<()>,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let _ = answered.try_send(());
    }
}

wayland_client::delegate_noop!(Heard: KestrelToplevelControlManagerV1);
wayland_client::delegate_noop!(Heard: ZxdgOutputManagerV1);
