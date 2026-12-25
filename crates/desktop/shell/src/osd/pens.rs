use std::os::fd::{AsFd, BorrowedFd};
use std::sync::{Arc, Mutex};
use std::thread;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use kestrel_protocols::pens::client::kestrel_pens_v1::{self, Action, KestrelPensV1, Kind};
use serde_json::json;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum};
use zbus::connection;
use zbus::object_server::SignalEmitter;

const NAME: &str = "com.lantharos.Roof.Pens";
const PATH: &str = "/com/lantharos/Roof/Pens";

type Device = (String, String, &'static str);

#[derive(Default, Clone)]
struct Devices(Arc<Mutex<Vec<Device>>>);

#[zbus::interface(name = "com.lantharos.Roof.Pens")]
impl Devices {
    #[zbus(property)]
    fn devices(&self) -> Vec<Device> {
        self.0.lock().expect("never poisoned").clone()
    }
}

#[derive(Default)]
struct State {
    pending: Vec<Device>,
    devices: Devices,
    changed: bool,
    actions: Vec<&'static str>,
    serial: u64,
}

pub(crate) struct Pens {
    connection: Connection,
    queue: EventQueue<State>,
    state: State,
    _pens: KestrelPensV1,
    changes: Sender<()>,
}

impl Pens {
    pub(crate) fn connect() -> Result<Self, adler::Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<State>(&connection)?;
        let pens = globals.bind(&queue.handle(), 1..=1, ())?;
        let mut state = State::default();
        queue.roundtrip(&mut state)?;
        state.changed = false;
        let (changes, changed) = async_channel::unbounded();
        let devices = state.devices.clone();
        thread::Builder::new()
            .name("roof-pens".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(serve(devices, changed)) {
                    eprintln!("shell: pens can't be listed: {error}");
                }
            })?;
        Ok(Self {
            connection,
            queue,
            state,
            _pens: pens,
            changes,
        })
    }
}

async fn serve(devices: Devices, changed: Receiver<()>) -> zbus::Result<()> {
    let bus = connection::Builder::session()
        .serve_at(PATH, devices.clone())
        .name(NAME)
        .build()
        .await?;
    let emitter = SignalEmitter::new(&bus, PATH)?;
    while changed.recv().await.is_ok() {
        devices.devices_changed(&emitter).await?;
    }
    Ok(())
}

impl Feed for Pens {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.connection.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        if let Some(guard) = self.queue.prepare_read() {
            let _ = guard.read();
        }
        let _ = self.queue.dispatch_pending(&mut self.state);
        if std::mem::take(&mut self.state.changed) {
            let _ = self.changes.try_send(());
        }
        if self.state.actions.is_empty() {
            return Vec::new();
        }
        self.state.serial += 1;
        let json = json!({"serial": self.state.serial, "actions": self.state.actions}).to_string();
        self.state.actions.clear();
        vec![Update {
            topic: "pen-actions",
            json,
        }]
    }
}

impl Dispatch<KestrelPensV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &KestrelPensV1,
        event: kestrel_pens_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use kestrel_pens_v1::Event;
        match event {
            Event::Pen {
                id,
                name,
                kind: WEnum::Value(kind),
            } => {
                let kind = if kind == Kind::Tablet {
                    "tablet"
                } else {
                    "screen"
                };
                state.pending.push((id, name, kind));
            }
            Event::Done => {
                let mut devices = state.devices.0.lock().expect("never poisoned");
                if *devices != state.pending {
                    *devices = std::mem::take(&mut state.pending);
                    state.changed = true;
                }
                state.pending.clear();
            }
            Event::Action {
                action: WEnum::Value(action),
            } => state.actions.push(match action {
                Action::Screenshot => "screenshot",
                Action::Start => "start",
                Action::Notes => "notes",
                _ => return,
            }),
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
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
