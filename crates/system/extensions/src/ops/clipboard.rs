use std::fs::File;
use std::io::{self, Read};
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_channel::{Receiver, Sender};
use async_executor::Executor;
use async_io::{Async, Timer};
use futures_lite::{AsyncWriteExt, future};
use rustix::fs::{Mode, OFlags, open, openat};
use serde::Deserialize;
use wayland_client::backend::WaylandError;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, delegate_noop, event_created_child,
};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self as device, ExtDataControlDeviceV1},
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_offer_v1::ExtDataControlOfferV1,
    ext_data_control_source_v1::{self as source, ExtDataControlSourceV1},
};

use crate::Error;
use crate::inbox::Outbox;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Copy {
    Text { text: String },
    Files { files: Vec<PathBuf> },
    Image { image: PathBuf, roots: Vec<PathBuf> },
}

type Contents = Vec<(&'static str, Arc<[u8]>)>;

fn image_data(path: &Path, roots: &[PathBuf]) -> Result<Contents, Error> {
    let mime = match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "jpeg" | "jpg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => return Err(i18n::t!(crate::L10N, "extension-image-type").into()),
    };
    let relative = roots
        .iter()
        .find_map(|root| path.strip_prefix(root).ok().map(|p| (root, p)))
        .ok_or(i18n::t!(crate::L10N, "extension-image-outside"))?;
    let flags = OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::RDONLY | OFlags::NONBLOCK;
    let mut fd = open(relative.0, flags, Mode::empty())?;
    for part in relative.1.components() {
        let std::path::Component::Normal(name) = part else {
            return Err(i18n::t!(crate::L10N, "extension-image-path").into());
        };
        fd = openat(fd, name, flags, Mode::empty())?;
    }
    let file = File::from(fd);
    let limit = 64 << 20;
    let info = file.metadata()?;
    if !info.is_file() || info.len() > limit {
        return Err(i18n::t!(crate::L10N, "extension-image-size").into());
    }
    let mut data = Vec::with_capacity(info.len() as usize);
    file.take(limit + 1).read_to_end(&mut data)?;
    if data.len() as u64 > limit {
        return Err(io::Error::from(io::ErrorKind::FileTooLarge).into());
    }
    Ok(vec![(mime, data.into())])
}

impl Copy {
    async fn contents(self) -> Result<Contents, Error> {
        match self {
            Self::Text { text } => {
                let data: Arc<[u8]> = text.into_bytes().into();
                Ok(["text/plain;charset=utf-8", "text/plain", "UTF8_STRING"]
                    .map(|mime| (mime, data.clone()))
                    .into())
            }
            Self::Files { files } => {
                let uris = files
                    .iter()
                    .map(|path| {
                        url::Url::from_file_path(path)
                            .map(String::from)
                            .map_err(|_| i18n::t!(crate::L10N, "extension-file-path"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(vec![
                    (
                        "text/uri-list",
                        format!("{}\r\n", uris.join("\r\n")).into_bytes().into(),
                    ),
                    (
                        "x-special/gnome-copied-files",
                        format!("copy\n{}", uris.join("\n")).into_bytes().into(),
                    ),
                ])
            }
            Self::Image { image, roots } => {
                blocking::unblock(move || image_data(&image, &roots)).await
            }
        }
    }
}

#[derive(Default)]
pub struct Clipboard {
    channel: Option<Sender<(u64, Copy)>>,
}

impl Clipboard {
    pub fn offer(
        &mut self,
        id: u64,
        value: Copy,
        executor: Arc<Executor<'static>>,
        outbox: Outbox,
    ) -> Result<(), String> {
        if self.channel.as_ref().is_none_or(Sender::is_closed) {
            let (tx, rx) = async_channel::bounded(16);
            let worker = executor.clone();
            executor
                .spawn(async move {
                    if let Err(error) = serve(&rx, &outbox, worker).await {
                        rx.close();
                        while let Ok((id, _)) = rx.try_recv() {
                            outbox.answer(id, Err(error.to_string()));
                        }
                    }
                })
                .detach();
            self.channel = Some(tx);
        }
        self.channel
            .as_ref()
            .expect("started")
            .try_send((id, value))
            .map_err(|e| e.to_string())
    }
}

struct Owner(Arc<Executor<'static>>);

async fn serve(
    rx: &Receiver<(u64, Copy)>,
    outbox: &Outbox,
    executor: Arc<Executor<'static>>,
) -> Result<(), Error> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Owner>(&connection)?;
    let handle = queue.handle();
    let seat: WlSeat = globals.bind(&handle, 1..=9, ())?;
    let manager: ExtDataControlManagerV1 = globals.bind(&handle, 1..=1, ())?;
    let device = manager.get_data_device(&seat, &handle, ());
    let socket = Async::new(connection.as_fd().try_clone_to_owned()?)?;
    let mut owner = Owner(executor);
    loop {
        queue.dispatch_pending(&mut owner)?;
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
        if let Some((id, value)) = item {
            drop(read);
            let answer = value.contents().await.map(|contents| {
                let source = manager.create_data_source(&handle, contents);
                for (mime, _) in source.data::<Contents>().expect("source contents") {
                    source.offer((*mime).to_owned());
                }
                device.set_selection(Some(&source));
                "null".to_owned()
            });
            outbox.answer(id, answer.map_err(|error| error.to_string()));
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

impl Dispatch<ExtDataControlSourceV1, Contents> for Owner {
    fn event(
        owner: &mut Self,
        source: &ExtDataControlSourceV1,
        event: source::Event,
        contents: &Contents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            source::Event::Cancelled => source.destroy(),
            source::Event::Send { mime_type, fd } => {
                let Some((_, data)) = contents.iter().find(|(mime, _)| *mime == mime_type) else {
                    return;
                };
                let data = data.clone();
                owner
                    .0
                    .spawn(async move {
                        if let Ok(mut pipe) = Async::new(File::from(fd)) {
                            future::or(
                                async {
                                    let _ = pipe.write_all(&data).await;
                                },
                                async {
                                    Timer::after(Duration::from_secs(30)).await;
                                },
                            )
                            .await;
                        }
                    })
                    .detach();
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtDataControlDeviceV1, ()> for Owner {
    fn event(
        _: &mut Self,
        device: &ExtDataControlDeviceV1,
        event: device::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            device::Event::DataOffer { id } => id.destroy(),
            device::Event::Finished => device.destroy(),
            _ => {}
        }
    }
    event_created_child!(Owner, ExtDataControlDeviceV1, [device::EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, ())]);
}

impl Dispatch<WlRegistry, GlobalListContents> for Owner {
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

delegate_noop!(Owner: ignore WlSeat);
delegate_noop!(Owner: ExtDataControlManagerV1);
delegate_noop!(Owner: ignore ExtDataControlOfferV1);
