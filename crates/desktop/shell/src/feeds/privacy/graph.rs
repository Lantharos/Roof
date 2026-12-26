use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::thread;

use pipewire as pw;
use pw::channel::Receiver;
use pw::client::{Client, ClientListener};
use pw::registry::{GlobalObject, RegistryRc};
use pw::spa::utils::dict::DictRef;
use pw::types::ObjectType;
use rustix::io::Errno;
use status::{folders, socket};

use super::apps::{self, Props, SEC_PID, Who};
use super::board::{Board, Capture, Device};

const APP_PID: &str = "application.process.id";
const CONSUMER: &str = "Stream/Input/";

struct Node {
    class: String,
    client: Option<u32>,
    device: bool,
}

impl Node {
    fn device(&self) -> Option<Device> {
        match self.class.as_str() {
            "Video/Source" if self.device => Some(Device::Camera),
            "Audio/Duplex" => Some(Device::Microphone),
            class if class.starts_with("Audio/Source") => Some(Device::Microphone),
            _ => None,
        }
    }
}

struct Peer {
    props: Props,
    identified: Option<Who>,
    _client: Client,
    _listener: ClientListener,
}

#[derive(Default)]
struct Graph {
    nodes: HashMap<u32, Node>,
    links: HashMap<u32, (u32, u32)>,
    peers: HashMap<u32, Peer>,
    daemon: Option<u32>,
    listed: bool,
    shown: Option<Vec<Capture>>,
}

impl Graph {
    fn captures(&mut self) -> Vec<Capture> {
        let mut found = Vec::new();
        for (output, input) in self.links.values() {
            let (Some(source), Some(consumer)) = (self.nodes.get(output), self.nodes.get(input))
            else {
                continue;
            };
            let Some(device) = source.device() else {
                continue;
            };
            if !consumer.class.starts_with(CONSUMER) {
                continue;
            }
            let Some(peer) = consumer.client.and_then(|id| self.peers.get_mut(&id)) else {
                continue;
            };
            let pid = number(&peer.props, SEC_PID);
            if pid.is_some() && pid == self.daemon {
                continue;
            }
            let who = peer
                .identified
                .get_or_insert_with(|| apps::identify(&peer.props))
                .clone();
            found.push(Capture {
                node: *input,
                device,
                who,
            });
        }
        found.sort_by_key(|capture| (capture.node, capture.device));
        found.dedup_by_key(|capture| (capture.node, capture.device));
        found
    }
}

fn number(props: &Props, key: &str) -> Option<u32> {
    props.get(key).and_then(|value| value.parse().ok())
}

fn owned(dict: &DictRef) -> Props {
    dict.iter()
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

pub(super) struct Graphs {
    stops: pw::channel::Sender<u32>,
}

impl Graphs {
    pub(super) fn stop(&self, node: u32) {
        let _ = self.stops.send(node);
    }
}

/// Follows which apps' streams the cameras and microphones feed, from the
/// PipeWire registry on a thread of its own.
pub(super) fn watch(board: Board) -> Graphs {
    let (stops, stopped) = pw::channel::channel();
    thread::Builder::new()
        .name("roof-privacy-graph".into())
        .spawn(move || {
            pw::init();
            let mut stopped = Some(stopped);
            let followed = socket::follow(&folders::runtime().join("pipewire-0"), || {
                let followed = follow(&board, &mut stopped);
                board.set_media(Vec::new());
                followed.is_ok()
            });
            if let Err(error) = followed {
                eprintln!("shell: cameras and microphones aren't followed: {error}");
            }
        })
        .expect("threads start");
    Graphs { stops }
}

fn follow(board: &Board, stopped: &mut Option<Receiver<u32>>) -> Result<(), pw::Error> {
    let mainloop = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&mainloop, None)?;
    let core = context.connect_rc(None)?;
    let registry = core.get_registry_rc()?;
    let graph = Rc::new(RefCell::new(Graph::default()));

    let changed = {
        let board = board.clone();
        move |graph: &RefCell<Graph>| {
            let mut graph = graph.borrow_mut();
            if !graph.listed {
                return;
            }
            let captures = graph.captures();
            if graph.shown.as_ref() != Some(&captures) {
                graph.shown = Some(captures.clone());
                board.set_media(captures);
            }
        }
    };
    let changed = Rc::new(changed);

    let quitting = mainloop.downgrade();
    let daemon = Rc::downgrade(&graph);
    let _core = core
        .add_listener_local()
        .info(move |info| {
            if let (Some(graph), Some(props)) = (daemon.upgrade(), info.props()) {
                graph.borrow_mut().daemon = props.get(APP_PID).and_then(|pid| pid.parse().ok());
            }
        })
        .done({
            let graph = Rc::downgrade(&graph);
            let changed = changed.clone();
            move |_, _| {
                if let Some(graph) = graph.upgrade() {
                    graph.borrow_mut().listed = true;
                    changed(&graph);
                }
            }
        })
        .error(move |id, _, code, message| {
            let already_gone = code == -Errno::NOENT.raw_os_error();
            if id == pw::core::PW_ID_CORE && !already_gone {
                eprintln!("shell: PipeWire went away: {message}");
                if let Some(mainloop) = quitting.upgrade() {
                    mainloop.quit();
                }
            }
        })
        .register();

    let _registry = registry
        .add_listener_local()
        .global({
            let graph = Rc::downgrade(&graph);
            let registry = registry.downgrade();
            let changed = changed.clone();
            move |global| {
                let (Some(graph), Some(registry)) = (graph.upgrade(), registry.upgrade()) else {
                    return;
                };
                if added(&graph, &registry, global, &changed) {
                    changed(&graph);
                }
            }
        })
        .global_remove({
            let graph = Rc::downgrade(&graph);
            let changed = changed.clone();
            move |id| {
                let Some(graph) = graph.upgrade() else {
                    return;
                };
                let removed = {
                    let mut graph = graph.borrow_mut();
                    graph.nodes.remove(&id).is_some()
                        || graph.links.remove(&id).is_some()
                        || graph.peers.remove(&id).is_some()
                };
                if removed {
                    changed(&graph);
                }
            }
        })
        .register();

    core.sync(0)?;

    let destroying = registry.clone();
    let received = stopped.take().expect("given back below");
    let stops = received.attach(mainloop.loop_(), move |node| {
        let _ = destroying.destroy_global(node);
    });

    mainloop.run();
    *stopped = Some(stops.deattach());
    Ok(())
}

fn added(
    graph: &Rc<RefCell<Graph>>,
    registry: &RegistryRc,
    global: &GlobalObject<&DictRef>,
    changed: &Rc<impl Fn(&RefCell<Graph>) + 'static>,
) -> bool {
    let Some(props) = global.props else {
        return false;
    };
    match global.type_ {
        ObjectType::Node => {
            let node = Node {
                class: props.get("media.class").unwrap_or_default().to_owned(),
                client: props.get("client.id").and_then(|id| id.parse().ok()),
                device: props.get("device.id").is_some(),
            };
            graph.borrow_mut().nodes.insert(global.id, node);
            true
        }
        ObjectType::Link => {
            let end = |key| props.get(key).and_then(|id| id.parse().ok());
            let (Some(output), Some(input)) = (end("link.output.node"), end("link.input.node"))
            else {
                return false;
            };
            graph.borrow_mut().links.insert(global.id, (output, input));
            true
        }
        ObjectType::Client => {
            let Ok(client) = registry.bind::<Client, _>(global) else {
                return false;
            };
            let listener = client
                .add_listener_local()
                .info(described(Rc::downgrade(graph), global.id, changed.clone()))
                .register();
            let peer = Peer {
                props: owned(props),
                identified: None,
                _client: client,
                _listener: listener,
            };
            graph.borrow_mut().peers.insert(global.id, peer);
            false
        }
        _ => false,
    }
}

fn described(
    graph: Weak<RefCell<Graph>>,
    id: u32,
    changed: Rc<impl Fn(&RefCell<Graph>) + 'static>,
) -> impl Fn(&pw::client::ClientInfoRef) + 'static {
    move |info| {
        let (Some(graph), Some(props)) = (graph.upgrade(), info.props()) else {
            return;
        };
        if let Some(peer) = graph.borrow_mut().peers.get_mut(&id) {
            peer.props = owned(props);
            peer.identified = None;
        }
        changed(&graph);
    }
}
