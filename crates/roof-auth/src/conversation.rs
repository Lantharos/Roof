use std::io;
use std::os::fd::BorrowedFd;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use serde_json::Value;

use crate::exchange::{Exchange, Halt, Reply};
use roof_status::outbox::{self, Inbox, Outbox};

enum Command {
    Begin { user: String, way: Option<String> },
    Answer(Vec<u8>),
    Cancel,
}

/// Lets an interface sign someone in: it posts `{do: "begin", user?, way?}`,
/// `{do: "answer", answer}` and `{do: "cancel"}` under `topic`, and hears
/// back questions, messages and the outcome under the same topic. Cancelling
/// ends a conversation even while it waits on the system, and nothing more is
/// heard from it.
pub struct Conversation {
    topic: &'static str,
    inbox: Inbox,
    commands: Sender<Command>,
    user: Option<String>,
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
                }
                .run(&received)
            })?;
        Ok(Self {
            topic,
            inbox,
            commands,
            user,
            halt,
        })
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
                let way = request["way"].as_str().map(String::from);
                Command::Begin { user, way }
            }
            Some("cancel") => {
                self.halt.stop();
                Command::Cancel
            }
            Some("answer") => match request["answer"].take() {
                Value::String(answer) => Command::Answer(answer.into_bytes()),
                _ => return false,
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
}

impl<E: Exchange> Talk<E> {
    fn run(mut self, commands: &Receiver<Command>) {
        for command in commands {
            if let Command::Begin { .. } = command {
                self.halt.resume();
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
            Command::Begin { user, way } => self.exchange.begin(&user, way.as_deref())?,
            Command::Answer(answer) => self.exchange.respond(answer)?,
            Command::Cancel => return self.exchange.cancel(),
        };
        while let Reply::Message { .. } = reply {
            self.tell(&reply);
            reply = self.exchange.acknowledge()?;
        }
        self.tell(&reply);
        Ok(())
    }

    fn tell(&self, reply: &Reply) {
        if self.halt.stopped() {
            return;
        }
        self.outbox.send(self.topic, reply.json().to_string());
    }
}
