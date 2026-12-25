mod board;
mod history;
mod input;

use std::fs;
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use adler::{Error, Feed, Update};
use async_channel::{Receiver, Sender};
use async_executor::{Executor, Task};
use async_io::{Async, Timer};
use feeds::Notifier;
use futures_lite::future;
use kestrel_protocols::input_mode::client::kestrel_input_mode_v1::KestrelInputModeV1;
use serde::Deserialize;
use serde_json::json;
use wayland_client::backend::WaylandError;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::ExtDataControlDeviceV1,
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_source_v1::ExtDataControlSourceV1,
};
use wayland_protocols_misc::zwp_input_method_v2::client::zwp_input_method_v2::ZwpInputMethodV2;
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1;

use crate::share::Texts;
use history::{Contents, Entry, Files, History, Payload};

pub(crate) struct Pickers {
    tx: Sender<Command>,
    out: Notifier,
    woken: OwnedFd,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
enum Command {
    Lock {
        locked: bool,
    },
    #[serde(skip)]
    Restore {
        generation: u64,
    },
    #[serde(skip)]
    Outlive {
        generation: u64,
    },
    Catalog {
        language: String,
    },
    Locate {
        picker: String,
    },
    Select {
        id: u64,
        paste: bool,
        terminal: bool,
    },
    Send {
        id: u64,
    },
    Remove {
        id: Option<u64>,
    },
    #[serde(skip)]
    Picture {
        mime: String,
        bytes: Vec<u8>,
    },
    Text {
        text: String,
    },
    Files {
        uris: Vec<String>,
        cut: bool,
    },
    Emoji {
        text: String,
        paste: bool,
        terminal: bool,
    },
    #[serde(skip)]
    Read {
        generation: u64,
        payload: Payload,
    },
    #[serde(skip)]
    Insert,
}

#[derive(Clone)]
pub(crate) struct Copier(Sender<Command>);
impl Copier {
    pub(crate) fn text(&self, text: String) {
        let _ = self.0.try_send(Command::Text { text });
    }
    pub(crate) fn picture(&self, mime: &'static str, bytes: Vec<u8>) {
        let _ = self.0.try_send(Command::Picture {
            mime: mime.into(),
            bytes,
        });
    }
}

impl Pickers {
    pub(crate) fn copier(&self) -> Copier {
        Copier(self.tx.clone())
    }

    pub(crate) fn start(texts: Texts) -> Result<Self, Error> {
        let (out, woken) = Notifier::new()?;
        let (tx, rx) = async_channel::unbounded();
        let feed = Self {
            tx: tx.clone(),
            out: out.clone(),
            woken,
        };
        thread::Builder::new()
            .name("roof-pickers".into())
            .spawn(move || {
                let executor = Arc::new(Executor::new());
                if let Err(error) =
                    async_io::block_on(executor.run(serve(executor.clone(), out, texts, tx, rx)))
                {
                    eprintln!("roof: pickers stopped: {error}");
                }
            })?;
        Ok(feed)
    }
}

impl Feed for Pickers {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }
    fn read(&mut self) -> Vec<Update> {
        self.out.drain(&self.woken)
    }
    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "picker" {
            return false;
        }
        if let Ok(command) = serde_json::from_str(json) {
            let _ = self.tx.try_send(command);
        }
        true
    }
}

struct Seat {
    exec: Arc<Executor<'static>>,
    tx: Sender<Command>,
    out: Notifier,
    texts: Texts,
    manager: ExtDataControlManagerV1,
    device: ExtDataControlDeviceV1,
    seat: WlSeat,
    mode: KestrelInputModeV1,
    method: ZwpInputMethodV2,
    keyboards: ZwpVirtualKeyboardManagerV1,
    active: bool,
    serial: u32,
    locating: String,
    request: u64,
    locked: bool,
    last: Option<Contents>,
    restoring: Option<Task<()>>,
    owned: Option<ExtDataControlSourceV1>,
    transfer: Option<Task<()>>,
    selection: u64,
    history: History,
    pending: Option<Insertion>,
    deadline: Option<Task<()>>,
}

struct Insertion {
    contents: Contents,
    text: Option<String>,
    terminal: bool,
}

impl Seat {
    fn command(&mut self, command: Command, handle: &QueueHandle<Self>) {
        match command {
            Command::Lock { locked } => {
                self.locked = locked;
                if locked {
                    self.transfer = None;
                    self.restoring = None;
                    self.pending = None;
                    self.deadline = None;
                    self.remember(None);
                    self.selection += 1;
                    self.history.remove(None);
                    self.publish();
                    self.files(None);
                    if self.owned.is_some() {
                        self.device.set_selection(None);
                    }
                }
            }
            _ if self.locked => {}
            Command::Restore { generation } => {
                if self.selection == generation && self.owned.is_some() {
                    if let Some(contents) = self.last.take() {
                        self.offer(contents, handle);
                    } else {
                        self.device.set_selection(None);
                    }
                }
            }
            Command::Outlive { generation } => {
                if self.selection == generation && self.owned.is_none() {
                    match self.last.clone().filter(history::lasting) {
                        Some(contents) => self.replace(contents, handle),
                        None => {
                            self.remember(None);
                            self.files(None);
                        }
                    }
                }
            }
            Command::Locate { picker } => {
                self.locating = picker;
                self.mode.locate();
            }
            Command::Catalog { language } => {
                let out = self.out.clone();
                self.exec
                    .spawn(async move {
                        match blocking::unblock(move || catalog(&language)).await {
                            Ok(data) => out.publish("picker-data", data),
                            Err(e) => eprintln!("roof: emoji data: {e}"),
                        }
                    })
                    .detach();
            }
            Command::Select {
                id,
                paste,
                terminal,
            } => {
                if let Some(contents) = self.history.select(id) {
                    self.publish();
                    self.select(contents, None, paste, terminal, handle);
                }
            }
            Command::Send { id } => {
                if let Some(text) = self.history.text(id) {
                    self.texts.send(text);
                }
            }
            Command::Remove { id } => {
                self.history.remove(id);
                self.publish();
            }
            Command::Picture { mime, bytes } => {
                if let Some(mime) = history::preferred(&[mime])
                    && let Some(Payload::Entry(entry)) = Payload::decode(mime, bytes.clone())
                {
                    self.history.add(entry);
                    self.publish();
                    self.files(None);
                    self.offer(vec![(mime, bytes.into())], handle);
                }
            }
            Command::Text { text } => {
                self.copy(text, handle);
            }
            Command::Files { uris, cut } => {
                let files = Files { uris, cut };
                self.offer(files.contents(), handle);
                self.files(Some(files));
            }
            Command::Emoji {
                text,
                paste,
                terminal,
            } => {
                if paste {
                    self.select(
                        history::plain(text.clone()),
                        Some(text),
                        true,
                        terminal,
                        handle,
                    );
                } else {
                    self.copy(text, handle);
                }
            }
            Command::Read {
                generation,
                payload,
            } => {
                if generation == self.selection {
                    match payload {
                        Payload::Entry(entry) => {
                            self.remember(Some(entry.contents.clone()));
                            self.history.add(entry);
                            self.publish();
                        }
                        Payload::Files(files) => {
                            self.remember(Some(files.contents()));
                            self.files(Some(files));
                        }
                    }
                }
            }
            Command::Insert => self.insert(handle),
        }
    }

    fn copy(&mut self, text: String, handle: &QueueHandle<Self>) {
        self.history.add(Entry::text(text.clone()));
        self.publish();
        self.files(None);
        self.offer(history::plain(text), handle);
    }

    fn select(
        &mut self,
        contents: Contents,
        text: Option<String>,
        paste: bool,
        terminal: bool,
        handle: &QueueHandle<Self>,
    ) {
        if !paste {
            self.files(None);
            self.offer(contents, handle);
            return;
        }
        self.pending = Some(Insertion {
            contents,
            text,
            terminal,
        });
        let tx = self.tx.clone();
        self.deadline = Some(self.exec.spawn(async move {
            Timer::after(Duration::from_millis(120)).await;
            let _ = tx.send(Command::Insert).await;
        }));
    }

    fn files(&self, files: Option<Files>) {
        self.out
            .publish("clipboard-files", json!(files).to_string())
    }
    fn publish(&self) {
        self.out
            .publish("clipboard-history", self.history.describe());
    }
}

fn catalog(language: &str) -> Result<String, Error> {
    let data = glib::system_data_dirs()
        .into_iter()
        .map(|dir| dir.join("luft"))
        .find(|dir| dir.join("characters.json").is_file())
        .ok_or("missing character catalog")?;
    let characters = fs::read_to_string(data.join("characters.json"))?;
    let font = fs::read("/usr/share/fonts/twemoji/Twemoji.ttf")?;
    let face = swash::FontRef::from_index(&font, 0).ok_or("invalid emoji font")?;
    let glyphs = face.charmap();
    let mut groups: serde_json::Value =
        serde_json::from_str(include_str!("../../../keyboard/emoji.json"))?;
    for group in groups.as_array_mut().expect("built-in emoji groups") {
        group["emoji"]
            .as_array_mut()
            .expect("built-in emoji")
            .retain(|entry| {
                let value = entry
                    .as_str()
                    .or_else(|| entry[0].as_str())
                    .expect("emoji text");
                value
                    .chars()
                    .filter(|c| !matches!(c, '\u{fe0f}' | '\u{200d}'))
                    .all(|c| glyphs.map(c) != 0)
            });
    }
    let mut languages = vec!["en".to_owned()];
    let region = language.replace('-', "_");
    for name in [region.split('_').next().unwrap_or("en"), &region] {
        if name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
            && !languages.iter().any(|value| value == name)
        {
            languages.push(name.to_owned());
        }
    }
    let annotations = languages
        .iter()
        .filter_map(|name| {
            fs::read_to_string(data.join(format!("emoji-annotations/{name}.json"))).ok()
        })
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        r#"{{"characters":{characters},"groups":{groups},"annotations":[{annotations}]}}"#
    ))
}

async fn serve(
    exec: Arc<Executor<'static>>,
    out: Notifier,
    texts: Texts,
    tx: Sender<Command>,
    rx: Receiver<Command>,
) -> Result<(), Error> {
    use kestrel_protocols::input_mode::client::kestrel_input_mode_manager_v1::KestrelInputModeManagerV1;
    use wayland_protocols_misc::zwp_input_method_v2::client::zwp_input_method_manager_v2::ZwpInputMethodManagerV2;
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Seat>(&connection)?;
    let handle = queue.handle();
    let seat: WlSeat = globals.bind(&handle, 1..=9, ())?;
    let manager: ExtDataControlManagerV1 = globals.bind(&handle, 1..=1, ())?;
    let device = manager.get_data_device(&seat, &handle, ());
    let modes: KestrelInputModeManagerV1 = globals.bind(&handle, 5..=5, ())?;
    let mode = modes.get_input_mode(&handle, ());
    let methods: ZwpInputMethodManagerV2 = globals.bind(&handle, 1..=1, ())?;
    let method = methods.get_input_method(&seat, &handle, ());
    let keyboards = globals.bind(&handle, 1..=1, ())?;
    let socket = Async::new(connection.as_fd().try_clone_to_owned()?)?;
    let mut state = Seat {
        exec,
        tx,
        out,
        texts,
        manager,
        device,
        seat,
        mode,
        method,
        keyboards,
        active: false,
        serial: 0,
        locating: String::new(),
        request: 0,
        locked: false,
        last: None,
        restoring: None,
        owned: None,
        transfer: None,
        selection: 0,
        history: History::default(),
        pending: None,
        deadline: None,
    };
    loop {
        queue.dispatch_pending(&mut state)?;
        connection.flush()?;
        let Some(read) = queue.prepare_read() else {
            continue;
        };
        let item = future::or(
            async { rx.recv().await.map(Some).map_err(Error::from) },
            async {
                socket.readable().await?;
                Ok(None)
            },
        )
        .await?;
        if let Some(command) = item {
            drop(read);
            state.command(command, &handle);
        } else {
            match read.read() {
                Err(WaylandError::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => {}
                result => {
                    result?;
                }
            }
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Seat {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
delegate_noop!(Seat: ignore WlSeat);
delegate_noop!(Seat: ExtDataControlManagerV1);
