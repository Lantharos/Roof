use std::thread;

use futures_lite::StreamExt;
use roof_status::outbox::Outbox;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

const NAME: &str = "com.lantharos.Speech1";
const PATH: &str = "/com/lantharos/Speech1";
const NOT_INSTALLED: &str = "com.lantharos.Speech1.Error.NotInstalled";
const UNSUPPORTED: &str = "com.lantharos.Speech1.Error.Unsupported";

#[derive(Clone)]
pub(super) struct Speech {
    session: Connection,
    outbox: Outbox,
}

impl Speech {
    pub(super) fn connect(session: Connection, outbox: Outbox) -> Self {
        let speech = Self { session, outbox };
        let follower = speech.clone();
        thread::Builder::new()
            .name("roof-osd-speech".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follower.follow()) {
                    eprintln!("roof-osd: dictation can't hear the speech service: {error}");
                }
            })
            .expect("threads start");
        speech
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
        thread::spawn(move || {
            let reply = zbus::block_on(speech.session.call_method(
                Some(NAME),
                PATH,
                Some(NAME),
                method,
                &body,
            ));
            let mut said = match &reply {
                Ok(reply) => answered(reply),
                Err(zbus::Error::MethodError(name, _, _)) if name.as_str() == NOT_INSTALLED => {
                    json!({ "event": "failed", "reason": "not-installed" })
                }
                Err(zbus::Error::MethodError(name, message, _)) if name.as_str() == UNSUPPORTED => {
                    json!({ "event": "failed", "reason": "unsupported", "language": message })
                }
                Err(error) => {
                    eprintln!("roof-osd: dictation's {method} didn't work: {error}");
                    json!({ "event": "failed", "reason": "other" })
                }
            };
            if said.is_object() {
                said["session"] = json!(session);
                speech.outbox.send("speech", said.to_string());
            }
        });
    }

    async fn follow(&self) -> zbus::Result<()> {
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(NAME)
            .path(PATH)
            .interface(NAME)
            .build()?;
        let mut signals = MessageStream::for_match_rule(rule, &self.session, None).await?;
        while let Some(signal) = signals.next().await {
            let signal = signal?;
            let body = signal.body();
            let heard = match signal.header().member().map(|member| member.as_str()) {
                Some("Partial") => {
                    json!({ "event": "partial", "text": body.deserialize::<String>()? })
                }
                Some("Typed") => json!({ "event": "typed", "text": body.deserialize::<String>()? }),
                Some("Level") => json!({ "event": "level", "level": body.deserialize::<f64>()? }),
                Some("Quiet") => json!({ "event": "quiet" }),
                _ => continue,
            };
            self.outbox.send("speech", heard.to_string());
        }
        Ok(())
    }
}
