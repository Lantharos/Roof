use std::sync::Arc;

use async_lock::OnceCell;
use feeds::outbox::Outbox;
use serde_json::{Value, json};
use status::bus::{self, Signals};
use zbus::connection::Builder;
use zbus::message::Type;
use zbus::{Connection, MatchRule};

const DICTATION: &str = "com.lantharos.Roof.Dictation";
const NAME: &str = "com.lantharos.Speech1";
const PATH: &str = "/com/lantharos/Speech1";
const NOT_INSTALLED: &str = "com.lantharos.Speech1.Error.NotInstalled";
const UNSUPPORTED: &str = "com.lantharos.Speech1.Error.Unsupported";

/// Dictation goes over a connection of its own, which the speech service knows by its name, as
/// writing down what was said may take longer than a call on the shared one.
#[derive(Clone)]
pub(super) struct Speech {
    connection: Arc<OnceCell<Connection>>,
    outbox: Outbox,
}

impl Speech {
    pub(super) fn new(outbox: Outbox) -> Self {
        Self {
            connection: Arc::default(),
            outbox,
        }
    }

    async fn connection(&self) -> zbus::Result<&Connection> {
        self.connection
            .get_or_try_init(async || {
                let connection = Builder::session().name(DICTATION).build().await?;
                let signals = follow(&connection).await?;
                let outbox = self.outbox.clone();
                bus::run("dictation can't hear the speech service", move || {
                    hear(signals, outbox)
                });
                Ok(connection)
            })
            .await
    }

    pub(super) fn start(&self, session: u64, layout: String) {
        self.ask(session, "Start", layout, |_| json!({ "event": "started" }));
    }

    pub(super) fn stop(&self, session: u64) {
        self.ask(session, "Stop", (), |reply| {
            let text: String = reply.body().deserialize().unwrap_or_default();
            json!({ "event": "stopped", "text": text })
        });
    }

    pub(super) fn cancel(&self) {
        self.ask(0, "Cancel", (), |_| Value::Null);
    }

    fn ask<B>(
        &self,
        session: u64,
        method: &'static str,
        body: B,
        answered: impl FnOnce(&zbus::Message) -> Value + Send + 'static,
    ) where
        B: serde::Serialize + zbus::zvariant::DynamicType + Send + 'static,
    {
        let speech = self.clone();
        bus::start(async move || {
            let asked = async {
                speech
                    .connection()
                    .await?
                    .call_method(Some(NAME), PATH, Some(NAME), method, &body)
                    .await
            };
            let reply = asked.await;
            let mut said = match &reply {
                Ok(reply) => answered(reply),
                Err(zbus::Error::MethodError(name, _, _)) if name.as_str() == NOT_INSTALLED => {
                    json!({ "event": "failed", "reason": "not-installed" })
                }
                Err(zbus::Error::MethodError(name, message, _)) if name.as_str() == UNSUPPORTED => {
                    json!({ "event": "failed", "reason": "unsupported", "language": message })
                }
                Err(error) => {
                    eprintln!("shell: dictation's {method} didn't work: {error}");
                    json!({ "event": "failed", "reason": "other" })
                }
            };
            if said.is_object() {
                said["session"] = json!(session);
                speech.outbox.send("speech", said.to_string());
            }
        });
    }
}

async fn follow(connection: &Connection) -> zbus::Result<Signals> {
    let heard = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .path(PATH)
        .interface(NAME)
        .build()?;
    Signals::follow(connection, [heard]).await
}

async fn hear(signals: Signals, outbox: Outbox) -> zbus::Result<()> {
    loop {
        let signal = signals.next().await?;
        let body = signal.body();
        let heard = match signal.header().member().map(|member| member.as_str()) {
            Some("Partial") => json!({ "event": "partial", "text": body.deserialize::<String>()? }),
            Some("Typed") => json!({ "event": "typed", "text": body.deserialize::<String>()? }),
            Some("Level") => json!({ "event": "level", "level": body.deserialize::<f64>()? }),
            Some("Quiet") => json!({ "event": "quiet" }),
            _ => continue,
        };
        outbox.send("speech", heard.to_string());
    }
}
