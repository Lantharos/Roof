use std::env;
use std::io::{self, Read, Write};
use std::os::fd::BorrowedFd;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use serde_json::{Value, json};

use crate::outbox::{self, Inbox, Outbox};

const SOCKET: &str = "/run/kestrel/authenticate";
const DEVELOPMENT_SOCKET: &str = "KESTREL_AUTHENTICATE_SOCK";
const LIMIT: usize = 64 * 1024;

enum Command {
    Begin,
    Answer(Vec<u8>),
    Cancel,
}

pub(crate) struct Unlock {
    inbox: Inbox,
    commands: Sender<Command>,
}

impl Unlock {
    pub(crate) fn start(user: String) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (commands, received) = mpsc::channel();
        thread::Builder::new()
            .name("roof-unlock".into())
            .spawn(move || Conversation::new(user, outbox).run(&received))?;
        Ok(Self { inbox, commands })
    }
}

impl Feed for Unlock {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "unlock" {
            return false;
        }
        let Ok(mut request) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let command = match request["do"].as_str() {
            Some("begin") => Command::Begin,
            Some("cancel") => Command::Cancel,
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

fn socket() -> String {
    env::var(DEVELOPMENT_SOCKET)
        .ok()
        .filter(|_| cfg!(debug_assertions))
        .unwrap_or_else(|| SOCKET.into())
}

struct Conversation {
    user: String,
    outbox: Outbox,
    stream: Option<UnixStream>,
    open: bool,
}

impl Conversation {
    fn new(user: String, outbox: Outbox) -> Self {
        Self {
            user,
            outbox,
            stream: None,
            open: false,
        }
    }

    fn run(mut self, commands: &Receiver<Command>) {
        for command in commands {
            if let Err(error) = self.handle(command) {
                self.stream = None;
                self.open = false;
                self.tell(json!({ "kind": "failed", "refused": false, "why": error.to_string() }));
            }
        }
    }

    fn handle(&mut self, command: Command) -> io::Result<()> {
        match command {
            Command::Begin => {
                self.close()?;
                self.open = true;
                let begin = json!({ "type": "create_session", "username": self.user, "mode": "lock-screen" });
                self.converse(serde_json::to_vec(&begin)?)
            }
            Command::Answer(mut answer) => {
                let mut message = Vec::with_capacity(answer.len() + 64);
                message.extend_from_slice(br#"{"type":"post_auth_message_response","response":"#);
                serde_json::to_writer(&mut message, &String::from_utf8_lossy(&answer))?;
                message.push(b'}');
                forget(&mut answer);
                self.converse(message)
            }
            Command::Cancel => self.close(),
        }
    }

    fn close(&mut self) -> io::Result<()> {
        if std::mem::take(&mut self.open) {
            self.request(serde_json::to_vec(&json!({ "type": "cancel_session" }))?)?;
        }
        Ok(())
    }

    fn converse(&mut self, first: Vec<u8>) -> io::Result<()> {
        let outcome = self.conclude(first)?;
        self.tell(outcome);
        Ok(())
    }

    fn conclude(&mut self, first: Vec<u8>) -> io::Result<Value> {
        let mut reply = self.request(first)?;
        loop {
            match reply["type"].as_str() {
                Some("success") => {
                    self.open = false;
                    return Ok(json!({ "kind": "success" }));
                }
                Some("error") => {
                    self.open = false;
                    let refused = reply["error_type"] == "auth_error";
                    return Ok(
                        json!({ "kind": "failed", "refused": refused, "why": reply["description"] }),
                    );
                }
                Some("auth_message") => {
                    let kind = reply["auth_message_type"].as_str().unwrap_or_default();
                    let text = &reply["auth_message"];
                    if matches!(kind, "secret" | "visible") {
                        return Ok(
                            json!({ "kind": "question", "text": text, "secret": kind == "secret" }),
                        );
                    }
                    self.tell(json!({ "kind": "message", "text": text, "error": kind == "error" }));
                    let respond = json!({ "type": "post_auth_message_response" });
                    reply = self.request(serde_json::to_vec(&respond)?)?;
                }
                _ => {
                    return Err(io::Error::other(
                        "the authenticator answered with something unknown",
                    ));
                }
            }
        }
    }

    fn request(&mut self, mut payload: Vec<u8>) -> io::Result<Value> {
        let stream = match &mut self.stream {
            Some(stream) => stream,
            None => self.stream.insert(UnixStream::connect(socket())?),
        };
        let mut frame = Vec::with_capacity(4 + payload.len());
        frame.extend_from_slice(&(payload.len() as u32).to_ne_bytes());
        frame.extend_from_slice(&payload);
        forget(&mut payload);
        let written = stream.write_all(&frame);
        forget(&mut frame);
        written?;
        let mut header = [0; 4];
        stream.read_exact(&mut header)?;
        let length = u32::from_ne_bytes(header) as usize;
        if length > LIMIT {
            return Err(io::Error::other("the authenticator sent too much"));
        }
        let mut body = vec![0; length];
        stream.read_exact(&mut body)?;
        Ok(serde_json::from_slice(&body)?)
    }

    fn tell(&self, message: Value) {
        self.outbox.send("unlock", message.to_string());
    }
}

fn forget(secret: &mut [u8]) {
    for byte in secret.iter_mut() {
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
}
