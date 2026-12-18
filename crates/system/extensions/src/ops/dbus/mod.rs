pub mod convert;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_executor::{Executor, Task};
use async_io::Timer;
use futures_lite::StreamExt;
use serde::Deserialize;
use serde_json::{Value, json};
use zbus::Structure;
use zbus::message::Type;
use zbus::proxy::MethodFlags;
use zbus::{Connection, MatchRule, Message, MessageStream, Proxy};

use crate::inbox::{Message as Sent, Outbox};

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(25);

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Bus {
    Session,
    System,
}

#[derive(Deserialize)]
pub struct Call {
    bus: Bus,
    destination: String,
    path: String,
    interface: String,
    method: String,
    #[serde(default)]
    signature: String,
    #[serde(default)]
    args: Vec<Value>,
    timeout: Option<f64>,
    #[serde(default)]
    interactive: bool,
    #[serde(default, rename = "noAutoStart")]
    no_auto_start: bool,
}

#[derive(Deserialize)]
pub struct Watch {
    bus: Bus,
    sender: Option<String>,
    path: Option<String>,
    interface: Option<String>,
    member: Option<String>,
}

pub struct Buses {
    pub(super) executor: Arc<Executor<'static>>,
    connections: HashMap<Bus, Connection>,
    watches: HashMap<u64, Task<()>>,
}

impl Buses {
    pub fn new(executor: Arc<Executor<'static>>, session: Connection) -> Self {
        Self {
            executor,
            connections: HashMap::from([(Bus::Session, session)]),
            watches: HashMap::new(),
        }
    }

    fn connection(&mut self, bus: Bus) -> Result<Connection, String> {
        if let Some(connection) = self.connections.get(&bus) {
            return Ok(connection.clone());
        }
        let connection = zbus::block_on(Connection::system()).map_err(|error| error.to_string())?;
        self.connections.insert(bus, connection.clone());
        Ok(connection)
    }

    pub fn call(&mut self, outbox: &Outbox, id: u64, call: Call) {
        let connection = match self.connection(call.bus) {
            Ok(connection) => connection,
            Err(error) => return outbox.answer(id, Err(error)),
        };
        let outbox = outbox.clone();
        self.executor
            .spawn(async move {
                outbox.answer(id, send(&connection, call).await);
            })
            .detach();
    }

    pub fn watch(&mut self, outbox: &Outbox, id: u64, watch: Watch) {
        let connection = match self.connection(watch.bus) {
            Ok(connection) => connection,
            Err(error) => return outbox.answer(id, Err(error)),
        };
        let outbox = outbox.clone();
        let task = self.executor.spawn(async move {
            if let Err(error) = follow(&connection, &watch, &outbox, id).await {
                eprintln!("roof-extensions: a signal can't be followed: {error}");
            }
        });
        self.watches.insert(id, task);
    }

    pub fn unwatch(&mut self, id: u64) {
        self.watches.remove(&id);
    }

    pub fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        self.executor.spawn(future).detach();
    }

    pub fn session(&self) -> Connection {
        self.connections[&Bus::Session].clone()
    }
}

async fn send(connection: &Connection, call: Call) -> Result<String, String> {
    let body = if call.args.is_empty() && call.signature.is_empty() {
        None
    } else {
        Some(
            convert::arguments(&call.signature, &call.args)?
                .build()
                .map_err(|error| error.to_string())?,
        )
    };
    let timeout = call
        .timeout
        .and_then(|seconds| Duration::try_from_secs_f64(seconds).ok())
        .filter(|duration| !duration.is_zero())
        .map(|duration| duration.min(Duration::from_secs(300)))
        .unwrap_or(DEFAULT_TIMEOUT);
    let answered = async {
        if call.interactive || call.no_auto_start {
            let mut flags = MethodFlags::empty();
            flags.set(MethodFlags::ALLOW_INTERACTIVE_AUTH, call.interactive);
            flags.set(MethodFlags::NO_AUTO_START, call.no_auto_start);
            let proxy = Proxy::new(connection, call.destination, call.path, call.interface).await?;
            if let Some(body) = body {
                proxy
                    .call_with_flags::<_, _, ()>(call.method, flags, &body)
                    .await?;
            } else {
                proxy
                    .call_with_flags::<_, _, ()>(call.method, flags, &())
                    .await?;
            }
            return Ok(json!([]));
        }
        let reply = if let Some(body) = body {
            connection
                .call_method(
                    Some(call.destination),
                    call.path,
                    Some(call.interface),
                    call.method,
                    &body,
                )
                .await?
        } else {
            connection
                .call_method(
                    Some(call.destination),
                    call.path,
                    Some(call.interface),
                    call.method,
                    &(),
                )
                .await?
        };
        Ok::<_, zbus::Error>(body_json(&reply))
    };
    futures_lite::future::or(
        async { answered.await.map_err(|error| error.to_string()) },
        async {
            Timer::after(timeout).await;
            Err("the call took too long".to_owned())
        },
    )
    .await
    .map(|reply| reply.to_string())
}

fn body_json(message: &Message) -> Value {
    let body = message.body();
    if body.signature().to_string().is_empty() {
        return json!([]);
    }
    body.deserialize::<Structure>()
        .map(|structure| Value::Array(structure.fields().iter().map(convert::json).collect()))
        .unwrap_or_else(|_| json!([]))
}

async fn follow(
    connection: &Connection,
    watch: &Watch,
    outbox: &Outbox,
    id: u64,
) -> zbus::Result<()> {
    let mut rule = MatchRule::builder().msg_type(Type::Signal);
    if let Some(sender) = &watch.sender {
        rule = rule.sender(sender.as_str());
    }
    if let Some(path) = &watch.path {
        rule = rule.path(path.as_str());
    }
    if let Some(interface) = &watch.interface {
        rule = rule.interface(interface.as_str());
    }
    if let Some(member) = &watch.member {
        rule = rule.member(member.as_str());
    }
    let mut stream = MessageStream::for_match_rule(rule.build()?, connection, None).await?;
    while let Some(message) = stream.next().await {
        let message = message?;
        let header = message.header();
        let event = json!({
            "sender": header.sender().map(|sender| sender.as_str()),
            "path": header.path().map(|path| path.as_str()),
            "interface": header.interface().map(|interface| interface.as_str()),
            "member": header.member().map(|member| member.as_str()),
            "args": body_json(&message),
        });
        outbox.send(Sent::Event(id, event.to_string()));
    }
    Ok(())
}
