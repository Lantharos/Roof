use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use feeds::outbox;
use futures_lite::{StreamExt, future};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use zbus::{Connection, proxy};

const TOPIC: &str = "extensions";
const CHANGES: &str = "{\"changes\":";

#[derive(Deserialize)]
struct Told {
    changes: Map<String, Value>,
}

#[proxy(
    interface = "com.lantharos.Roof.Extensions",
    default_service = "com.lantharos.Roof.Extensions",
    default_path = "/com/lantharos/Roof/Extensions"
)]
trait Host {
    fn desktop(&self, event: &str) -> zbus::Result<String>;
    #[zbus(signal)]
    fn views_changed(&self) -> zbus::Result<()>;
}

pub(crate) struct Extensions {
    inbox: outbox::Inbox,
    events: Sender<String>,
}

impl Extensions {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (updates, inbox) = outbox::channel()?;
        let (events, receiving) = async_channel::unbounded();
        thread::Builder::new()
            .name("roof-extensions".into())
            .spawn(move || {
                if let Err(e) = zbus::block_on(serve(updates, receiving)) {
                    eprintln!("roof: extension controls stopped: {e}");
                }
            })?;
        Ok(Self { inbox, events })
    }
}

impl Feed for Extensions {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }
    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }
    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic == TOPIC {
            let _ = self.events.try_send(json.to_owned());
        }
        false
    }
}

enum Event {
    Owner(bool),
    Refresh,
    FromShell(String),
    Closed,
}

async fn serve(updates: outbox::Outbox, events: Receiver<String>) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    bus.request_name("com.lantharos.Roof.Shell").await?;
    let host = HostProxy::new(&bus).await?;
    let mut owners = host.inner().receive_owner_changed().await?;
    let mut changed = host.receive_views_changed().await?;
    let mut state = Map::new();
    let mut told = false;
    let mut previous = String::new();
    loop {
        let event = future::or(
            async { events.recv().await.map_or(Event::Closed, Event::FromShell) },
            future::or(
                async {
                    owners
                        .next()
                        .await
                        .map_or(Event::Closed, |owner| Event::Owner(owner.is_some()))
                },
                async {
                    changed
                        .next()
                        .await
                        .map_or(Event::Closed, |_| Event::Refresh)
                },
            ),
        )
        .await;
        let request = match event {
            Event::Closed => break,
            Event::Owner(false) => {
                updates.send(TOPIC, "[]".into());
                previous.clear();
                told = false;
                continue;
            }
            Event::Owner(true) => {
                if state.is_empty() {
                    continue;
                }
                told = true;
                json!({ "state": state }).to_string()
            }
            Event::Refresh => "{}".to_string(),
            Event::FromShell(message) => {
                if message.starts_with(CHANGES)
                    && let Ok(Told { changes }) = serde_json::from_str(&message)
                {
                    state.extend(changes);
                    if std::mem::replace(&mut told, true) {
                        message
                    } else {
                        json!({ "state": state }).to_string()
                    }
                } else {
                    message
                }
            }
        };
        match host.desktop(&request).await {
            Ok(views) if views != previous => {
                updates.send(TOPIC, views.clone());
                previous = views;
            }
            Ok(_) => (),
            Err(error) => {
                told = false;
                eprintln!("roof: extension controls: {error}");
            }
        }
    }
    Ok(())
}
