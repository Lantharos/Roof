use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use feeds::outbox;
use futures_lite::future;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use status::bus;
use status::signals::Signals;
use zbus::message::Type;
use zbus::{MatchRule, Message};

const TOPIC: &str = "extensions";
const CHANGES: &str = "{\"changes\":";
const HOST: &str = "com.lantharos.Roof.Extensions";
const PATH: &str = "/com/lantharos/Roof/Extensions";
const GONE: &str = r#"{"whole":true,"changed":[],"removed":[],"actions":[]}"#;
const NOTHING: &str = "null";

#[derive(Deserialize)]
struct Told {
    changes: Map<String, Value>,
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

fn heard(signal: &Message) -> Event {
    match signal.body().deserialize::<(String, String, String)>() {
        Ok((_, _, owner)) => Event::Owner(!owner.is_empty()),
        Err(_) => Event::Refresh,
    }
}

async fn serve(updates: outbox::Outbox, events: Receiver<String>) -> zbus::Result<()> {
    let session = bus::session().await?;
    session.request_name("com.lantharos.Roof.Shell").await?;
    let changed = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(HOST)
        .path(PATH)
        .interface(HOST)
        .member("ViewsChanged")
        .build()?;
    let mut signals = Signals::follow(&session, [bus::owner(HOST)?, changed]).await?;
    let mut state = Map::new();
    let mut known = false;
    loop {
        let event = future::or(
            async { Ok(events.recv().await.map_or(Event::Closed, Event::FromShell)) },
            async { signals.next().await.map(|signal| heard(&signal)) },
        )
        .await?;
        let request = match event {
            Event::Closed => break,
            Event::Owner(false) => {
                updates.send(TOPIC, GONE.into());
                known = false;
                continue;
            }
            Event::Owner(true) => {
                known = false;
                None
            }
            Event::Refresh => known.then(|| "{}".into()),
            Event::FromShell(message) => {
                if message.starts_with(CHANGES)
                    && let Ok(Told { changes }) = serde_json::from_str(&message)
                {
                    state.extend(changes);
                    known.then_some(message)
                } else {
                    Some(message)
                }
            }
        };
        if state.is_empty() {
            continue;
        }
        let whole = (!known).then(|| json!({ "state": state, "whole": true }).to_string());
        for request in whole.into_iter().chain(request) {
            let answer = signals
                .during(session.call_method(Some(HOST), PATH, Some(HOST), "Desktop", &(request,)))
                .await
                .and_then(|reply| reply.body().deserialize::<String>());
            match answer {
                Ok(views) => {
                    known = true;
                    if views != NOTHING {
                        updates.send(TOPIC, views);
                    }
                }
                Err(error) => {
                    known = false;
                    eprintln!("roof: extension controls: {error}");
                }
            }
        }
    }
    Ok(())
}
