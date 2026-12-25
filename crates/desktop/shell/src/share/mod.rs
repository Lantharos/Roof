mod admit;
mod files;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use async_io::Timer;
use feeds::Notifier;
use futures_lite::{StreamExt, future};
use gio::prelude::*;
use i18n::t;
use serde::Deserialize;
use serde_json::json;
use zbus::{Connection, Proxy, fdo, interface, message::Header};

use admit::Admission;
use files::{Batch, Offered};

const NAME: &str = "com.lantharos.Roof.Share";
const PATH: &str = "/com/lantharos/Roof/Share";
const POST: &str = "com.lantharos.Luft.Post";
const POST_PATH: &str = "/com/lantharos/Luft/Post";

type Devices = Vec<(String, String, String, String, bool)>;

#[derive(Deserialize)]
struct Choice {
    serial: u64,
    device: Option<String>,
    app: Option<String>,
}

enum Payload {
    Files(Vec<String>),
    Text(String),
}

struct Active {
    serial: u64,
    answer: Sender<Choice>,
}

struct State {
    out: Notifier,
    admission: Admission,
    current: Mutex<Option<Active>>,
    sequence: AtomicU64,
}

struct Dialog<'a>(&'a State);
impl Drop for Dialog<'_> {
    fn drop(&mut self) {
        self.0.out.publish("send-sheet", "null".into());
        self.0.out.publish("send-peers", "[]".into());
        *self.0.current.lock().expect("dialog") = None;
    }
}

struct Share(Arc<State>);

#[interface(name = "com.lantharos.Roof.Share")]
impl Share {
    async fn send(
        &self,
        files: Offered,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> fdo::Result<()> {
        let (dialog, serial, answer) = self.0.open()?;
        let app = self.0.admission.check(bus, &header).await?;
        let batch = blocking::unblock(move || Batch::receive(files, &app)).await?;
        dialog.show(bus, batch, serial, answer).await
    }
}

impl State {
    fn open(&self) -> fdo::Result<(Dialog<'_>, u64, Receiver<Choice>)> {
        let mut current = self.current.lock().expect("dialog");
        if current.is_some() {
            return Err(fdo::Error::AccessDenied(t!(
                crate::L10N,
                "send-already-open"
            )));
        }
        let serial = self.sequence.fetch_add(1, Ordering::Relaxed);
        let (answer, rx) = async_channel::bounded(1);
        *current = Some(Active { serial, answer });
        Ok((Dialog(self), serial, rx))
    }
}

async fn discover(bus: &Connection, out: &Notifier) -> zbus::Result<()> {
    let proxy = Proxy::new(bus, POST, POST_PATH, POST).await?;
    let mut sightings = proxy.receive_property_changed::<Devices>("Devices").await;
    let mut scanning = proxy.receive_property_changed::<bool>("Scanning").await;
    let devices: Devices = proxy.get_property("Devices").await?;
    out.publish("send-peers", json!(devices).to_string());
    future::or(
        async {
            while let Some(update) = sightings.next().await {
                out.publish("send-peers", json!(update.get().await?).to_string());
            }
            Ok(())
        },
        async {
            proxy.call::<_, _, ()>("Scan", &()).await?;
            while let Some(update) = scanning.next().await {
                if !update.get().await? {
                    Timer::after(Duration::from_secs(5)).await;
                    proxy.call::<_, _, ()>("Scan", &()).await?;
                }
            }
            Ok(())
        },
    )
    .await
}

impl Dialog<'_> {
    async fn choose(&self, bus: &Connection, answer: Receiver<Choice>) -> fdo::Result<Choice> {
        future::or(answer.recv(), async {
            if let Err(e) = discover(bus, &self.0.out).await {
                eprintln!("roof: nearby devices: {e}");
            }
            std::future::pending().await
        })
        .await
        .map_err(|_| fdo::Error::NoReply(t!(crate::L10N, "send-closed")))
    }

    async fn text(
        &self,
        bus: &Connection,
        serial: u64,
        answer: Receiver<Choice>,
        text: String,
    ) -> fdo::Result<()> {
        self.0.out.publish(
            "send-sheet",
            json!({"serial":serial,"names":[],"apps":[]}).to_string(),
        );
        if let Some(device) = self.choose(bus, answer).await?.device {
            let proxy = Proxy::new(bus, POST, POST_PATH, POST).await?;
            proxy
                .call::<_, _, String>("SendText", &(device, text))
                .await?;
        }
        Ok(())
    }

    async fn show(
        &self,
        bus: &Connection,
        batch: Batch,
        serial: u64,
        answer: Receiver<Choice>,
    ) -> fdo::Result<()> {
        let names = batch
            .paths
            .iter()
            .map(|path| path.file_name().expect("file name").to_string_lossy())
            .collect::<Vec<_>>();
        self.0.out.publish(
            "send-sheet",
            json!({"serial":serial,"names":names,"apps":batch.apps}).to_string(),
        );
        let choice = self.choose(bus, answer).await?;
        if let Some(device) = choice.device {
            let paths: Vec<_> = batch
                .paths
                .iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect();
            let proxy = Proxy::new(bus, POST, POST_PATH, POST).await?;
            proxy.call::<_, _, String>("Send", &(device, paths)).await?;
            batch.keep();
        } else if let Some(app) = choice.app.filter(|id| batch.apps.contains(id)) {
            blocking::unblock(move || {
                let app = gio::AppInfo::all()
                    .into_iter()
                    .find(|entry| entry.id().is_some_and(|id| id.as_str() == app))
                    .ok_or_else(|| fdo::Error::Failed(t!(crate::L10N, "send-unavailable")))?;
                let files = batch
                    .paths
                    .iter()
                    .map(gio::File::for_path)
                    .collect::<Vec<_>>();
                app.launch(&files, gio::AppLaunchContext::NONE)
                    .map_err(|err| fdo::Error::Failed(err.to_string()))?;
                batch.keep();
                Ok::<_, fdo::Error>(())
            })
            .await?;
        }
        Ok(())
    }
}

/// Asks for a device and sends it a text.
pub(crate) struct Texts(Sender<Payload>);

impl Texts {
    pub(crate) fn send(&self, text: String) {
        let _ = self.0.try_send(Payload::Text(text));
    }
}

pub(crate) struct SendSheet {
    state: Arc<State>,
    woken: OwnedFd,
    drops: Sender<Payload>,
}

impl SendSheet {
    pub(crate) fn texts(&self) -> Texts {
        Texts(self.drops.clone())
    }

    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (out, woken) = Notifier::new()?;
        let state = Arc::new(State {
            out,
            admission: Admission::default(),
            current: Mutex::default(),
            sequence: AtomicU64::new(1),
        });
        let (drops, rx) = async_channel::bounded(1);
        let worker = state.clone();
        thread::Builder::new()
            .name("roof-share".into())
            .spawn(move || {
                if let Err(e) = zbus::block_on(serve(worker, rx)) {
                    eprintln!("roof: send service: {e}");
                }
            })?;
        Ok(Self {
            state,
            woken,
            drops,
        })
    }
}

impl Feed for SendSheet {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }
    fn read(&mut self) -> Vec<Update> {
        self.state.out.drain(&self.woken)
    }
    fn receive(&mut self, topic: &str, json: &str) -> bool {
        match topic {
            "send-focus" => {
                *self.state.admission.focus.lock().expect("focus") = serde_json::from_str(json).ok()
            }
            "send-drop" => {
                if let Ok(uris) = serde_json::from_str(json) {
                    let _ = self.drops.try_send(Payload::Files(uris));
                }
            }
            "send-choice" => {
                if let Ok(choice) = serde_json::from_str::<Choice>(json)
                    && let Some(dialog) = self.state.current.lock().expect("dialog").as_ref()
                    && dialog.serial == choice.serial
                {
                    let _ = dialog.answer.try_send(choice);
                }
            }
            _ => return false,
        }
        true
    }
}

async fn serve(state: Arc<State>, drops: Receiver<Payload>) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    bus.object_server().at(PATH, Share(state.clone())).await?;
    bus.request_name(NAME).await?;
    blocking::unblock(files::sweep).await;
    while let Ok(payload) = drops.recv().await {
        if let Ok((dialog, serial, answer)) = state.open() {
            let uris = match payload {
                Payload::Files(uris) => uris,
                Payload::Text(text) => {
                    if let Err(error) = dialog.text(&bus, serial, answer, text).await {
                        eprintln!("roof: Post: {error}")
                    }
                    continue;
                }
            };
            let batch = blocking::unblock(move || Batch::dropped(uris)).await;
            match batch {
                Ok(batch) => {
                    if let Err(e) = dialog.show(&bus, batch, serial, answer).await {
                        eprintln!("roof: send files: {e}")
                    }
                }
                Err(e) => eprintln!("roof: drop files: {e}"),
            }
        }
    }
    Ok(())
}
