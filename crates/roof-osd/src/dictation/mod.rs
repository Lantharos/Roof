mod notices;
mod paste;
mod speech;
mod typing;

use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use roof_status::outbox::{self, Inbox};
use serde::Deserialize;
use serde_json::json;
use zbus::Connection;

use notices::Notices;
use speech::Speech;
use typing::Typing;

const DICTATION: &str = "com.lantharos.Roof.Dictation";

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "kebab-case")]
enum Asked {
    Start {
        session: u64,
        layout: String,
    },
    Stop {
        session: u64,
    },
    Cancel,
    Preedit {
        text: String,
    },
    Commit {
        text: String,
    },
    ClearPreedit,
    Paste {
        text: String,
    },
    Notify {
        title: String,
        body: String,
        action: String,
    },
}

pub(crate) struct DictationFeed {
    typing: Typing,
    speech: Speech,
    notices: Notices,
}

pub(crate) struct SpeechFeed {
    heard: Inbox,
}

impl DictationFeed {
    pub(crate) fn connect() -> Result<(Self, SpeechFeed), adler::Error> {
        let session = zbus::block_on(async {
            let session = Connection::session().await?;
            session.request_name(DICTATION).await?;
            Ok::<_, zbus::Error>(session)
        })?;
        let (outbox, heard) = outbox::channel()?;
        let dictation = Self {
            typing: Typing::connect()?,
            speech: Speech::connect(session.clone(), outbox),
            notices: Notices::new(session),
        };
        Ok((dictation, SpeechFeed { heard }))
    }
}

impl Feed for SpeechFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.heard.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        let heard: Vec<String> = self
            .heard
            .drain()
            .into_iter()
            .map(|update| update.json)
            .collect();
        if heard.is_empty() {
            return Vec::new();
        }
        vec![Update {
            topic: "speech",
            json: format!("[{}]", heard.join(",")),
        }]
    }
}

impl Feed for DictationFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.typing.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.typing
            .changed()
            .map(|field| Update {
                topic: "field",
                json: json!({ "active": field.active, "activations": field.activations })
                    .to_string(),
            })
            .into_iter()
            .collect()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "dictation" {
            return false;
        }
        let Ok(asked) = serde_json::from_str::<Asked>(json) else {
            return false;
        };
        match asked {
            Asked::Start { session, layout } => self.speech.start(session, layout),
            Asked::Stop { session } => self.speech.stop(session),
            Asked::Cancel => self.speech.cancel(),
            Asked::Preedit { text } => self.typing.preedit(&text),
            Asked::Commit { text } => self.typing.commit(&text),
            Asked::ClearPreedit => self.typing.clear(),
            Asked::Paste { text } => paste::paste(text),
            Asked::Notify {
                title,
                body,
                action,
            } => self.notices.show(title, body, action),
        }
        false
    }
}
