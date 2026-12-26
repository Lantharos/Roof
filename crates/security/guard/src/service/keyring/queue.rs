use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use async_channel::{Receiver, Sender};
use futures_lite::future;
use serde_json::{Value, json};
use status::sounds;
use zbus::Connection;
use zbus::message::Header;

use super::channel::Channel;
use super::dialog::Dialog;
use super::request::{ALLOWED, ALTERNATIVE, DENIED, DISMISSED, Kind};
use crate::permissions::left_bus;
use crate::screensaver::Shield;
use crate::service::OnScreen;

/// Where an entered secret goes: the pipe Luft Keyring reads, or the
/// channel luft-pinentry handed over.
pub(super) enum Secret {
    Pipe(File),
    Channel(Arc<Channel>),
}

/// Who asks for a prompt, and for which of theirs.
pub(super) struct Caller {
    key: String,
    left: Left,
}

impl Caller {
    pub(super) fn of(header: &Header<'_>, bus: &Connection, handle: &str) -> Self {
        let bus = bus.clone();
        let sender = sender(header).to_owned();
        Self {
            key: key(header, handle),
            left: Left(Some(Box::pin(async move { left_bus(&bus, &sender).await }))),
        }
    }
}

pub(super) fn key(header: &Header<'_>, handle: &str) -> String {
    format!("{} {handle}", sender(header))
}

fn sender<'a>(header: &'a Header<'_>) -> &'a str {
    header
        .sender()
        .map(|sender| sender.as_str())
        .unwrap_or_default()
}

/// Says once that a caller has left the bus.
struct Left(Option<Pin<Box<dyn Future<Output = ()> + Send>>>);

impl Left {
    fn poll(&mut self, context: &mut Context<'_>) -> bool {
        let gone = self
            .0
            .as_mut()
            .is_some_and(|left| left.as_mut().poll(context).is_ready());
        if gone {
            self.0 = None;
        }
        gone
    }
}

struct Call {
    caller: Caller,
    kind: Kind,
    prompt: Value,
    secret: Option<Secret>,
    answer: Sender<(u32, bool)>,
}

impl Call {
    fn answer(self, response: u32, remember: bool) {
        let _ = self.answer.try_send((response, remember));
    }

    fn measured(&self) -> Option<Arc<Channel>> {
        match &self.secret {
            Some(Secret::Channel(channel)) if self.prompt["request"]["quality"] == true => {
                Some(channel.clone())
            }
            _ => None,
        }
    }

    fn shown(&self) -> Value {
        let mut shown = self.prompt.clone();
        shown["measured"] = json!(self.measured().is_some());
        shown
    }
}

enum Event {
    Call(Call),
    Close(String),
    Said(Value),
    Ended,
    Unlocked,
}

#[derive(Clone)]
pub(super) struct Queue(Sender<Event>);

impl Queue {
    pub(super) fn new(
        program: PathBuf,
        bus: Connection,
        shield: Arc<Shield>,
        on_screen: OnScreen,
    ) -> (Self, Prompts) {
        let (events, inbox) = async_channel::unbounded();
        let prompts = Prompts {
            program,
            bus,
            on_screen,
            shield,
            inbox,
            waiting: VecDeque::new(),
            refused: HashSet::new(),
            active: None,
        };
        (Self(events), prompts)
    }

    /// Asks the person, and gives back their answer and whether to remember it.
    pub(super) async fn ask(
        &self,
        caller: Caller,
        kind: Kind,
        prompt: Value,
        secret: Option<Secret>,
    ) -> (u32, bool) {
        if crate::service::kiosk::kiosk() {
            return (DISMISSED, false);
        }
        let (answer, answered) = async_channel::bounded(1);
        let call = Call {
            caller,
            kind,
            prompt,
            secret,
            answer,
        };
        if self.0.send(Event::Call(call)).await.is_err() {
            return (DISMISSED, false);
        }
        answered.recv().await.unwrap_or((DISMISSED, false))
    }

    pub(super) async fn close(&self, key: String) {
        let _ = self.0.send(Event::Close(key)).await;
    }
}

struct Active {
    caller: Caller,
    kind: Kind,
    pending: Option<Call>,
    closing: bool,
    dialog: Dialog,
}

/// The prompts the keyring and luft-pinentry are waiting on, shown one at a
/// time while the screen is unlocked.
pub(crate) struct Prompts {
    program: PathBuf,
    bus: Connection,
    on_screen: OnScreen,
    shield: Arc<Shield>,
    inbox: Receiver<Event>,
    waiting: VecDeque<Call>,
    refused: HashSet<String>,
    active: Option<Active>,
}

impl Prompts {
    pub(crate) async fn run(mut self) {
        while let Some(event) = self.next_event().await {
            match event {
                Event::Call(call) => self.receive(call).await,
                Event::Close(key) => self.close(&key).await,
                Event::Said(said) => self.heard(said).await,
                Event::Ended => self.ended().await,
                Event::Unlocked => self.show_next().await,
            }
        }
    }

    async fn next_event(&mut self) -> Option<Event> {
        let Self {
            inbox,
            active,
            shield,
            waiting,
            ..
        } = self;
        let held = !waiting.is_empty() && shield.locked();
        let (dialog, asking) = match active {
            Some(active) => (Some(&mut active.dialog), Some(&mut active.caller)),
            None => (None, None),
        };
        let mut callers: Vec<&mut Caller> = asking
            .into_iter()
            .chain(waiting.iter_mut().map(|call| &mut call.caller))
            .collect();
        let called = async { inbox.recv().await.ok() };
        let said = async {
            match dialog {
                Some(dialog) => Some(match dialog.hear().await {
                    Some(said) => Event::Said(said),
                    None => Event::Ended,
                }),
                None => future::pending().await,
            }
        };
        let left = future::poll_fn(|context| {
            callers
                .iter_mut()
                .find_map(|caller| caller.left.poll(context).then(|| caller.key.clone()))
                .map_or(Poll::Pending, |key| Poll::Ready(Some(Event::Close(key))))
        });
        let unlocked = async {
            if !held {
                return future::pending().await;
            }
            shield.unlocked().await;
            Some(Event::Unlocked)
        };
        future::or(called, future::or(said, future::or(left, unlocked))).await
    }

    async fn receive(&mut self, call: Call) {
        if call.kind == Kind::Password && self.refused.remove(&call.caller.key) {
            return call.answer(DENIED, false);
        }
        match &mut self.active {
            Some(active) if active.caller.key == call.caller.key && !active.closing => {
                if call.kind == Kind::Password && active.kind == Kind::Password {
                    if let Some(earlier) = active.pending.take() {
                        earlier.answer(DISMISSED, false);
                    }
                    active.dialog.tell(&json!({ "retry": call.shown() })).await;
                    active.pending = Some(call);
                } else {
                    self.waiting.push_front(call);
                    self.respond(DISMISSED, false).await;
                }
            }
            _ => {
                self.waiting.push_back(call);
                self.show_next().await;
            }
        }
    }

    async fn close(&mut self, key: &str) {
        self.refused.remove(key);
        if self
            .active
            .as_ref()
            .is_some_and(|active| active.caller.key == key)
        {
            self.respond(DISMISSED, false).await;
        }
        let (closed, kept) = self
            .waiting
            .drain(..)
            .partition(|call| call.caller.key == key);
        self.waiting = kept;
        for call in closed {
            call.answer(DISMISSED, false);
        }
    }

    async fn show_next(&mut self) {
        while self.active.is_none() && !self.shield.locked() {
            let Some(mut call) = self.waiting.pop_front() else {
                return;
            };
            match Dialog::open(&self.program, &call.shown(), self.on_screen.show()).await {
                Ok(dialog) => {
                    if call.kind == Kind::Password {
                        sounds::play(&self.bus, sounds::NOTE).await;
                    }
                    self.active = Some(Active {
                        caller: Caller {
                            key: call.caller.key.clone(),
                            left: Left(call.caller.left.0.take()),
                        },
                        kind: call.kind,
                        pending: Some(call),
                        closing: false,
                        dialog,
                    });
                }
                Err(error) => {
                    eprintln!("guard: the keyring prompt can't be shown: {error}");
                    call.answer(DISMISSED, false);
                }
            }
        }
    }

    async fn heard(&mut self, said: Value) {
        let remember = said["remember"] == true;
        if said["allowed"] == true {
            self.respond(ALLOWED, remember).await;
        } else if said["denied"] == true {
            if let Some(active) = self
                .active
                .as_ref()
                .filter(|active| active.pending.is_none())
            {
                if self.refused.len() >= 64 {
                    self.refused.clear();
                }
                self.refused.insert(active.caller.key.clone());
            }
            self.respond(DENIED, remember).await;
        } else if said["alternative"] == true {
            self.respond(ALTERNATIVE, false).await;
        } else if let Some(secret) = said["entered"].as_str() {
            self.enter(secret, remember).await;
        } else if let Some(secret) = said["measure"].as_str() {
            self.measure(secret).await;
        }
    }

    async fn enter(&mut self, secret: &str, remember: bool) {
        let Some(mut call) = self
            .active
            .as_mut()
            .and_then(|active| active.pending.take())
        else {
            return;
        };
        let delivered = match call.secret.take() {
            Some(Secret::Pipe(mut pipe)) => pipe.write_all(secret.as_bytes()),
            Some(Secret::Channel(channel)) => channel.deliver(secret).await,
            None => Ok(()),
        };
        match delivered {
            Ok(()) => call.answer(ALLOWED, remember),
            Err(error) => {
                eprintln!("guard: what was typed can't be handed over: {error}");
                call.answer(DISMISSED, false);
                self.respond(DISMISSED, false).await;
            }
        }
    }

    async fn measure(&mut self, secret: &str) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        let Some(channel) = active.pending.as_ref().and_then(Call::measured) else {
            return;
        };
        let score = channel.measure(secret).await;
        active.dialog.tell(&json!({ "score": score })).await;
    }

    async fn respond(&mut self, response: u32, remember: bool) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if let Some(call) = active.pending.take() {
            call.answer(response, remember);
        }
        active.closing = true;
        active.dialog.tell(&json!({ "close": true })).await;
    }

    async fn ended(&mut self) {
        if let Some(call) = self.active.take().and_then(|active| active.pending) {
            call.answer(DISMISSED, false);
        }
        self.show_next().await;
    }
}
