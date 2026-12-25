mod board;
use kestrel_protocols::workspaces::client::kestrel_workspace_manager_v1::KestrelWorkspaceManagerV1;
mod input;
mod login;
mod service;
mod trial;

use kestrel_protocols::input_mode::client::kestrel_input_mode_v1::KestrelInputModeV1;
use std::collections::{BTreeMap, BTreeSet};
use std::os::fd::{AsFd, BorrowedFd};

use adler::{Feed, Update};
use serde_json::{Value, json};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_output::Transform, wl_registry::WlRegistry};
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop, event_created_child,
};
use wayland_protocols_wlr::output_management::v1::client::{
    zwlr_output_configuration_head_v1::ZwlrOutputConfigurationHeadV1,
    zwlr_output_configuration_v1::{self as config, ZwlrOutputConfigurationV1 as Configuration},
    zwlr_output_head_v1::{self as head, ZwlrOutputHeadV1 as Display},
    zwlr_output_manager_v1::{self as manager, ZwlrOutputManagerV1 as Manager},
    zwlr_output_mode_v1::{self as mode, ZwlrOutputModeV1 as Resolution},
};

pub(crate) struct Monitors {
    connection: Connection,
    queue: EventQueue<Layout>,
    manager: Manager,
    layout: Layout,
    service: service::Service,
    trial: trial::Trial,
    _input: KestrelInputModeV1,
    workspaces: KestrelWorkspaceManagerV1,
}

#[derive(Clone, Default)]
struct Layout {
    board: Option<(bool, String)>,
    hot_corner: Option<String>,
    direct: BTreeSet<String>,
    orientation_managed: bool,
    question: Option<trial::Question>,
    heads: Vec<Head>,
    serial: u32,
    changed: bool,
}

#[derive(Clone)]
struct Head {
    name: String,
    make: String,
    model: String,
    serial: String,
    adaptive: Option<bool>,
    display: Display,
    built_in: bool,
    enabled: bool,
    position: (i32, i32),
    scale: f64,
    transform: Transform,
    modes: Vec<Mode>,
    current: Option<Resolution>,
}

#[derive(Clone)]
struct Mode {
    resolution: Resolution,
    size: (i32, i32),
    refresh: i32,
    preferred: bool,
}

impl Head {
    fn mode(&self, mirror: Option<(i32, i32)>, leaving_mirror: bool) -> Option<&Mode> {
        self.modes
            .iter()
            .filter(|mode| mirror.is_none_or(|size| mode.size == size))
            .max_by_key(|mode| {
                (
                    !leaving_mirror && self.current.as_ref() == Some(&mode.resolution),
                    mode.preferred,
                    mode.refresh,
                )
            })
    }
}

impl Layout {
    fn describe(&self) -> String {
        let active = || self.heads.iter().filter(|h| h.enabled);
        let built_in: Vec<_> = active().filter(|h| h.built_in).map(|h| &h.name).collect();
        let mirrored: Vec<_> = active()
            .filter(|h| active().any(|other| h.name != other.name && h.position == other.position))
            .map(|h| &h.name)
            .collect();
        let direct: BTreeMap<_, _> = active()
            .filter(|h| {
                !h.built_in && self.direct.contains(&h.name) && !mirrored.contains(&&h.name)
            })
            .map(|h| (&h.name, format!("{}:{}:{}", h.make, h.model, h.serial)))
            .collect();
        json!({"serial":self.serial,"choices":self.choices(),"current":self.current(),
            "primary":active().next().map(|h|&h.name),"direct":direct,"builtIn":built_in,"mirrored":mirrored}).to_string()
    }

    fn common_size(&self) -> Option<(i32, i32)> {
        self.heads
            .first()?
            .modes
            .iter()
            .map(|mode| mode.size)
            .filter(|size| {
                self.heads
                    .iter()
                    .skip(1)
                    .all(|head| head.modes.iter().any(|mode| mode.size == *size))
            })
            .max_by_key(|(w, h)| w * h)
    }

    fn current(&self) -> &'static str {
        let mut active = self.heads.iter().filter(|head| head.enabled);
        if active.clone().all(|head| head.built_in) {
            return "built-in-only";
        }
        if self.heads.iter().any(|head| head.built_in) && active.clone().all(|head| !head.built_in)
        {
            return "external-only";
        }
        if let Some(first) = active.next()
            && active.clone().next().is_some()
            && active.all(|head| head.position == first.position)
        {
            return "mirror";
        }
        "join"
    }

    fn choices(&self) -> Vec<&'static str> {
        let mut modes = Vec::new();
        if self.heads.len() > 1 {
            if self.common_size().is_some() {
                modes.push("mirror")
            }
            modes.push("join");
            if self.heads.iter().any(|head| head.built_in)
                && self.heads.iter().any(|head| !head.built_in)
            {
                modes.extend(["external-only", "built-in-only"]);
            }
        }
        modes
    }
}

impl Monitors {
    pub(crate) fn connect() -> Result<Self, adler::Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<Layout>(&connection)?;
        let manager: Manager = globals.bind(&queue.handle(), 4..=4, ())?;
        let input = input::listen(&globals, &queue.handle())?;
        let workspaces = globals.bind(&queue.handle(), 4..=4, ())?;
        let trial = trial::Trial::listen(&globals, queue.handle())?;
        let service = service::Service::start(
            queue.handle(),
            manager.clone(),
            connection.clone(),
            trial.clone(),
        )?;
        connection.flush()?;
        Ok(Self {
            connection,
            queue,
            manager,
            layout: Layout::default(),
            service,
            trial,
            _input: input,
            workspaces,
        })
    }

    fn switch(&self, choice: &str) {
        let layout = &self.layout;
        let mirror = if choice == "mirror" {
            layout.common_size()
        } else {
            None
        };
        let leaving_mirror = layout.current() == "mirror";
        let qh = self.queue.handle();
        let config = self.manager.create_configuration(layout.serial, &qh, None);
        let mut left = 0;
        let shared_scale = layout
            .heads
            .iter()
            .filter(|head| head.enabled)
            .map(|head| head.scale)
            .reduce(f64::min)
            .unwrap_or(1.);
        for head in &layout.heads {
            if (choice == "external-only" && head.built_in)
                || (choice == "built-in-only" && !head.built_in)
            {
                config.disable_head(&head.display);
                continue;
            }
            let Some(mode) = head.mode(mirror, leaving_mirror) else {
                config.destroy();
                return;
            };
            let enabled = config.enable_head(&head.display, &qh, ());
            enabled.set_mode(&mode.resolution);
            enabled.set_position(left, 0);
            if mirror.is_some() {
                enabled.set_scale(shared_scale);
                enabled.set_transform(Transform::Normal);
            } else {
                let width = match head.transform {
                    Transform::_90
                    | Transform::_270
                    | Transform::Flipped90
                    | Transform::Flipped270 => mode.size.1,
                    _ => mode.size.0,
                };
                left += (f64::from(width) / head.scale).round() as i32;
                enabled.set_scale(head.scale);
            }
        }
        config.apply();
        let _ = self.connection.flush();
    }
}

impl Feed for Monitors {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.connection.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        if let Some(guard) = self.queue.prepare_read() {
            let _ = guard.read();
        }
        let _ = self.queue.dispatch_pending(&mut self.layout);
        let _ = self.connection.flush();
        let mut updates = Vec::new();
        updates.extend(self.layout.board_update());
        if std::mem::take(&mut self.layout.changed) {
            self.service.publish(&self.layout);
            updates.push(Update {
                topic: "monitors",
                json: self.layout.describe(),
            });
        }
        if let Some(question) = self.layout.question.take() {
            if matches!(question, trial::Question::Answered) {
                self.service.share_with_login();
            }
            updates.push(question.update());
        }
        if let Some(output) = self.layout.hot_corner.take() {
            updates.push(Update {
                topic: "hot-corner",
                json: json!({ "output": output }).to_string(),
            });
        }
        updates
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic == "board" {
            board::request(&self.workspaces, json);
            let _ = self.connection.flush();
            return true;
        }
        if topic == "display-change" {
            if let Ok(keep) = serde_json::from_str(json) {
                self.trial.answer(&self.connection, keep);
                let _ = self.connection.flush();
            }
            return true;
        }
        if topic != "switch-monitor" {
            return false;
        }
        if let Ok(request) = serde_json::from_str::<Value>(json)
            && request["serial"] == self.layout.serial
            && let Some(choice) = request["choice"].as_str()
            && self.layout.choices().contains(&choice)
        {
            self.switch(choice);
        }
        true
    }
}

impl Dispatch<Manager, ()> for Layout {
    event_created_child!(Layout, Manager, [manager::EVT_HEAD_OPCODE => (Display, ())]);

    fn event(
        layout: &mut Self,
        _: &Manager,
        event: manager::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            manager::Event::Head { head } => layout.heads.push(Head {
                display: head,
                name: String::new(),
                make: String::new(),
                model: String::new(),
                serial: String::new(),
                adaptive: None,
                built_in: false,
                enabled: false,
                position: (0, 0),
                scale: 1.,
                transform: Transform::Normal,
                modes: Vec::new(),
                current: None,
            }),
            manager::Event::Done { serial } => {
                layout.serial = serial;
                layout.changed = true;
            }
            _ => {}
        }
    }
}

impl Dispatch<Display, ()> for Layout {
    event_created_child!(Layout, Display, [head::EVT_MODE_OPCODE => (Resolution, ())]);

    fn event(
        layout: &mut Self,
        display: &Display,
        event: head::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(head) = layout
            .heads
            .iter_mut()
            .find(|head| head.display == *display)
        else {
            return;
        };
        match event {
            head::Event::Name { name } => {
                head.built_in = ["eDP", "LVDS", "DSI"]
                    .iter()
                    .any(|prefix| name.starts_with(prefix));
                head.name = name;
            }
            head::Event::Make { make } => head.make = make,
            head::Event::Model { model } => head.model = model,
            head::Event::SerialNumber { serial_number } => head.serial = serial_number,
            head::Event::AdaptiveSync {
                state: WEnum::Value(state),
            } => head.adaptive = Some(state == head::AdaptiveSyncState::Enabled),
            head::Event::Mode { mode } => head.modes.push(Mode {
                resolution: mode,
                size: (0, 0),
                refresh: 0,
                preferred: false,
            }),
            head::Event::Enabled { enabled } => head.enabled = enabled != 0,
            head::Event::Position { x, y } => head.position = (x, y),
            head::Event::Transform {
                transform: WEnum::Value(transform),
            } => head.transform = transform,
            head::Event::Scale { scale } => head.scale = scale,
            head::Event::CurrentMode { mode } => head.current = Some(mode),
            head::Event::Finished => {
                layout.heads.retain(|head| head.display != *display);
                display.release();
            }
            _ => {}
        }
    }
}

impl Dispatch<Resolution, ()> for Layout {
    fn event(
        layout: &mut Self,
        resolution: &Resolution,
        event: mode::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(mode) = layout
            .heads
            .iter_mut()
            .flat_map(|head| &mut head.modes)
            .find(|mode| mode.resolution == *resolution)
        else {
            return;
        };
        match event {
            mode::Event::Size { width, height } => mode.size = (width, height),
            mode::Event::Refresh { refresh } => mode.refresh = refresh,
            mode::Event::Preferred => mode.preferred = true,
            mode::Event::Finished => {
                for head in &mut layout.heads {
                    head.modes.retain(|mode| mode.resolution != *resolution);
                }
                resolution.release();
            }
            _ => {}
        }
    }
}

impl Dispatch<Configuration, service::Reply> for Layout {
    fn event(
        layout: &mut Self,
        config: &Configuration,
        event: config::Event,
        reply: &service::Reply,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Some(reply) = reply {
            let applied = matches!(event, config::Event::Succeeded);
            if applied && let Some(question) = &reply.question {
                layout.question = Some(question.clone());
            }
            let _ = reply.applied.try_send(applied);
        } else if matches!(event, config::Event::Failed) {
            eprintln!("shell: display configuration failed");
        }
        config.destroy();
    }
}

delegate_noop!(Layout: ignore ZwlrOutputConfigurationHeadV1);
impl Dispatch<WlRegistry, GlobalListContents> for Layout {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
