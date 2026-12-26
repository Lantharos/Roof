use super::{
    Command, Seat,
    history::{self, Contents, Payload},
};
use async_io::{Async, Timer};
use futures_lite::{AsyncReadExt, AsyncWriteExt, future};
use rustix::pipe::{PipeFlags, pipe_with};
use std::fs::File;
use std::os::fd::AsFd;
use std::sync::Mutex;
use std::time::Duration;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self as device, ExtDataControlDeviceV1},
    ext_data_control_offer_v1::{self as offer, ExtDataControlOfferV1},
    ext_data_control_source_v1::{self as source, ExtDataControlSourceV1},
};

type Mimes = Mutex<Vec<String>>;

const REPLACED_WITHIN: Duration = Duration::from_millis(100);
const FIELD_TEXT: usize = 1 << 20;

impl Seat {
    pub(super) fn remember(&mut self, contents: Option<Contents>) {
        let text = contents
            .as_ref()
            .and_then(history::words)
            .filter(|text| text.len() <= FIELD_TEXT);
        self.out
            .publish("clipboard-text", serde_json::json!(text).to_string());
        self.last = contents;
    }

    pub(super) fn offer(&mut self, contents: Contents, handle: &QueueHandle<Self>) {
        self.remember(Some(contents.clone()));
        self.replace(contents, handle);
    }

    pub(super) fn replace(&mut self, contents: Contents, handle: &QueueHandle<Self>) {
        self.transfer = None;
        self.outliving = None;
        self.selection += 1;
        let source = self.manager.create_data_source(handle, contents);
        for (mime, _) in source.data::<Contents>().expect("source contents") {
            source.offer((*mime).to_owned());
        }
        self.device.set_selection(Some(&source));
        self.owned = Some(source);
    }

    /// Offers what was copied once its app is gone. Apps also let go of a selection right before
    /// they make the next one, so that gets a moment to arrive.
    fn outlive(&mut self) {
        let tx = self.tx.clone();
        let generation = self.selection;
        let transfer = self.transfer.take();
        self.outliving = Some(self.exec.spawn(async move {
            if let Some(transfer) = transfer {
                transfer.await;
            }
            Timer::after(REPLACED_WITHIN).await;
            let _ = tx.send(Command::Outlive { generation }).await;
        }));
    }

    fn receive(&mut self, offer: &ExtDataControlOfferV1) {
        self.transfer = None;
        self.selection += 1;
        self.outliving = None;
        self.remember(None);
        self.files(None);
        let mimes = offer
            .data::<Mimes>()
            .expect("offer formats")
            .lock()
            .expect("formats");
        let Some(mime) = history::preferred(&mimes) else {
            return;
        };
        let cut = history::cut(&mimes);
        let Ok((reader, writer)) = pipe_with(PipeFlags::CLOEXEC) else {
            return;
        };
        offer.receive(mime.to_owned(), writer.as_fd());
        let tx = self.tx.clone();
        let generation = self.selection;
        self.transfer = Some(self.exec.spawn(async move {
            let Ok(pipe) = Async::new(File::from(reader)) else {
                return;
            };
            let mut bytes = Vec::new();
            let mut stream = pipe.take(history::limit(mime) + 1);
            if future::or(
                async { stream.read_to_end(&mut bytes).await.is_ok() },
                async {
                    Timer::after(Duration::from_secs(3)).await;
                    false
                },
            )
            .await
                && let Some(mut payload) =
                    blocking::unblock(move || Payload::decode(mime, bytes)).await
            {
                if let Payload::Files(files) = &mut payload {
                    files.cut |= cut;
                }
                let _ = tx
                    .send(Command::Read {
                        generation,
                        payload,
                    })
                    .await;
            }
        }));
    }
}

impl Dispatch<ExtDataControlDeviceV1, ()> for Seat {
    fn event(
        state: &mut Self,
        device: &ExtDataControlDeviceV1,
        event: device::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            device::Event::Selection { id } => {
                if !state.locked && state.owned.is_none() {
                    match &id {
                        Some(offer) => state.receive(offer),
                        None => state.outlive(),
                    }
                }
                if let Some(offer) = id {
                    offer.destroy();
                }
            }
            device::Event::PrimarySelection { id: Some(id) } => id.destroy(),
            device::Event::Finished => device.destroy(),
            _ => {}
        }
    }
    event_created_child!(Seat, ExtDataControlDeviceV1, [
        device::EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, Mimes::default()),
    ]);
}

impl Dispatch<ExtDataControlOfferV1, Mimes> for Seat {
    fn event(
        _: &mut Self,
        _: &ExtDataControlOfferV1,
        event: offer::Event,
        mimes: &Mimes,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let offer::Event::Offer { mime_type } = event {
            mimes.lock().expect("formats").push(mime_type);
        }
    }
}
impl Dispatch<ExtDataControlSourceV1, Contents> for Seat {
    fn event(
        owner: &mut Self,
        source: &ExtDataControlSourceV1,
        event: source::Event,
        contents: &Contents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            source::Event::Cancelled => {
                if owner.owned.as_ref() == Some(source) {
                    owner.owned = None;
                }
                source.destroy();
            }
            source::Event::Send { mime_type, fd } => {
                let Some((_, data)) = contents.iter().find(|(mime, _)| *mime == mime_type) else {
                    return;
                };
                let data = data.clone();
                owner
                    .exec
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
