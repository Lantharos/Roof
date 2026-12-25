use std::io;
use std::os::fd::BorrowedFd;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use serde_json::{Value, json};

use crate::exchange::{Exchange, Halt, Reply, SessionStart};
use crate::secret::Secret;
use feeds::outbox::{self, Inbox, Outbox};

enum Command {
    Begin {
        user: String,
        way: Option<String>,
        round: u64,
    },
    Answer(Secret),
    Cancel,
    Start(SessionStart),
}

/// Lets an interface sign someone in: it posts
/// `{do: "begin", user?, way?, round}`, `{do: "answer", answer}` and
/// `{do: "cancel"}` under `topic`, and hears back questions, messages and the
/// outcome under the same topic, each with the `round` that began it, so what
/// an earlier conversation said on its way out can be told apart. Cancelling
/// ends a conversation even while it waits on the system. On the login screen
/// `{do: "start", command, environment}` then starts the session of whoever
/// signed in, and `{kind: "started"}` says it will begin once the interface
/// quits.
pub struct Conversation {
    topic: &'static str,
    inbox: Inbox,
    commands: Sender<Command>,
    user: Option<String>,
    round: u64,
    halt: Halt,
}

impl Conversation {
    /// `user` is who signs in when the interface names nobody.
    pub fn start(
        topic: &'static str,
        user: Option<String>,
        exchange: impl Exchange,
    ) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (commands, received) = mpsc::channel();
        let halt = exchange.halt();
        thread::Builder::new()
            .name(format!("roof-{topic}"))
            .spawn(move || {
                Talk {
                    topic,
                    outbox,
                    halt: exchange.halt(),
                    exchange,
                    round: 0,
                }
                .run(&received)
            })?;
        Ok(Self {
            topic,
            inbox,
            commands,
            user,
            round: 0,
            halt,
        })
    }

    pub fn halt(&self) -> Halt {
        self.halt.clone()
    }
}

impl Drop for Conversation {
    fn drop(&mut self) {
        self.halt.stop();
    }
}

impl Feed for Conversation {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != self.topic {
            return false;
        }
        let Ok(mut request) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let command = match request["do"].as_str() {
            Some("begin") => {
                let named = request["user"].as_str().map(String::from);
                let Some(user) = named.or_else(|| self.user.clone()) else {
                    return false;
                };
                self.round = request["round"].as_u64().unwrap_or_default();
                Command::Begin {
                    user,
                    way: request["way"].as_str().map(String::from),
                    round: self.round,
                }
            }
            Some("cancel") => {
                self.halt.cancel(self.round);
                Command::Cancel
            }
            Some("answer") => match request["answer"].take() {
                Value::String(answer) => Command::Answer(Secret::new(answer.into_bytes())),
                _ => return false,
            },
            Some("start") => match SessionStart::asked(&request) {
                Some(start) => Command::Start(start),
                None => return false,
            },
            _ => return false,
        };
        let _ = self.commands.send(command);
        false
    }
}

struct Talk<E> {
    topic: &'static str,
    outbox: Outbox,
    halt: Halt,
    exchange: E,
    round: u64,
}

impl<E: Exchange> Talk<E> {
    fn run(mut self, commands: &Receiver<Command>) {
        for command in commands {
            if let Command::Begin { round, .. } = command {
                if !self.halt.resume(round) {
                    continue;
                }
                self.round = round;
            }
            if let Err(error) = self.handle(command) {
                let _ = self.exchange.cancel();
                self.tell(&Reply::Failed {
                    refused: false,
                    why: error.to_string(),
                });
            }
        }
    }

    fn handle(&mut self, command: Command) -> io::Result<()> {
        let mut reply = match command {
            Command::Begin { user, way, .. } => self.exchange.begin(&user, way.as_deref())?,
            Command::Answer(answer) => self.exchange.respond(answer.into_bytes())?,
            Command::Cancel => return self.exchange.cancel(),
            Command::Start(start) => {
                start.on(&mut self.exchange)?;
                self.send(json!({ "kind": "started" }));
                return Ok(());
            }
        };
        while let Reply::Message { .. } | Reply::Listening = reply {
            self.tell(&reply);
            reply = self.exchange.acknowledge()?;
        }
        self.tell(&reply);
        Ok(())
    }

    fn tell(&self, reply: &Reply) {
        if !self.halt.stopped() {
            self.send(reply.json());
        }
    }

    fn send(&self, mut said: Value) {
        said["round"] = self.round.into();
        self.outbox.send(self.topic, said.to_string());
    }
}
