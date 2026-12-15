use std::io;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Receiver, Sender};

use serde_json::json;

use super::Event;
use crate::unlock::{connect, request};

pub(super) struct Reader {
    stream: Option<UnixStream>,
}

impl Reader {
    pub(super) fn idle() -> Self {
        Self { stream: None }
    }

    pub(super) fn begin(&mut self, begins: &Sender<UnixStream>) -> io::Result<()> {
        let stream = connect()?;
        self.stream = Some(stream.try_clone()?);
        begins
            .send(stream)
            .map_err(|_| io::Error::other("the reader thread is gone"))
    }

    pub(super) fn cancel(&mut self) {
        if let Some(stream) = self.stream.take() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

pub(super) fn listen(user: &str, begins: &Receiver<UnixStream>, events: &Sender<Event>) {
    for mut stream in begins {
        let ended = converse(user, &mut stream, events).unwrap_or(false);
        if events.send(Event::Ended(ended)).is_err() {
            return;
        }
    }
}

fn converse(user: &str, stream: &mut UnixStream, events: &Sender<Event>) -> io::Result<bool> {
    let begin = json!({ "type": "create_session", "username": user, "mode": "fingerprint" });
    let mut reply = request(stream, serde_json::to_vec(&begin)?)?;
    loop {
        match reply["type"].as_str() {
            Some("success") => return Ok(true),
            Some("auth_message") => {
                let kind = reply["auth_message_type"].as_str().unwrap_or_default();
                if matches!(kind, "secret" | "visible") {
                    return Ok(false);
                }
                let _ = events.send(Event::Message {
                    error: kind == "error",
                });
                let respond = json!({ "type": "post_auth_message_response" });
                reply = request(stream, serde_json::to_vec(&respond)?)?;
            }
            _ => return Ok(false),
        }
    }
}
