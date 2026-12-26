use std::env;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::exchange::{Exchange, Halt, Reply};
use crate::secret::{Secret, forget};

const SOCKET: &str = "/run/kestrel/authenticate";
const DEVELOPMENT_SOCKET: &str = "LUFT_AUTHENTICATE_SOCK";
const LIMIT: usize = 64 * 1024;
const WAY_QUESTION: &str =
    "Sign in with (fingerprint/security-key/smart-card/recovery-key/password): ";
const FINGERPRINT_QUESTION: &str = "Touch the fingerprint reader, or type password: ";
const PASSWORD: &str = "password";
const FINGERPRINT: &str = "fingerprint";

/// The way a login screen conversation signs in. The interface may change it
/// while greetd's rules wait on the fingerprint reader, which then gives way
/// to the password.
#[derive(Clone)]
pub struct Picked(Arc<Mutex<String>>);

impl Default for Picked {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(PASSWORD.into())))
    }
}

impl Picked {
    pub fn pick(&self, way: &str) {
        way.clone_into(&mut self.0.lock().expect("never poisoned"));
    }

    fn way(&self) -> String {
        self.0.lock().expect("never poisoned").clone()
    }
}

/// A conversation over greetd's protocol, with greetd itself on the login
/// screen or with Luft's authenticator for an account that's signed in.
pub struct Authenticator {
    socket: PathBuf,
    mode: Option<&'static str>,
    picked: Picked,
    stream: Option<UnixStream>,
    open: bool,
    listening: bool,
    notice: Option<String>,
    held: Option<Secret>,
    cut: Arc<AtomicBool>,
    halt: Halt,
}

impl Authenticator {
    /// Luft's authenticator, which checks the account the caller runs as.
    /// `mode` is how it confirms when no other way is picked.
    pub fn signed_in(mode: &'static str) -> Self {
        let socket = env::var_os(DEVELOPMENT_SOCKET)
            .filter(|_| cfg!(debug_assertions))
            .map_or_else(|| SOCKET.into(), PathBuf::from);
        Self::at(socket, Some(mode), Picked::default())
    }

    /// greetd itself, listening at `socket` for the login screen it started.
    pub fn greetd(socket: PathBuf, picked: Picked) -> Self {
        Self::at(socket, None, picked)
    }

    fn at(socket: PathBuf, mode: Option<&'static str>, picked: Picked) -> Self {
        Self {
            socket,
            mode,
            picked,
            stream: None,
            open: false,
            listening: false,
            notice: None,
            held: None,
            cut: Arc::default(),
            halt: Halt::default(),
        }
    }

    /// Connects again after a halt cut the last connection. greetd keeps a
    /// session it was asked about after its client left, so one left from
    /// before is cancelled first.
    fn connect(&mut self) -> io::Result<()> {
        if self.cut.swap(false, Ordering::SeqCst) {
            self.stream = None;
            self.open = false;
        }
        if self.stream.is_none() {
            let stream = UnixStream::connect(&self.socket)?;
            let reached = stream.try_clone()?;
            let cut = Arc::clone(&self.cut);
            self.halt.reached(move || {
                cut.store(true, Ordering::SeqCst);
                let _ = reached.shutdown(Shutdown::Both);
            })?;
            self.stream = Some(stream);
            if self.mode.is_none() {
                self.send(Secret::new(serde_json::to_vec(
                    &json!({ "type": "cancel_session" }),
                )?))?;
            }
        }
        Ok(())
    }

    /// greetd keeps a session whose sign-in failed until it's cancelled.
    fn keeps_failed_sessions(&self) -> bool {
        self.mode.is_none()
    }

    fn request(&mut self, payload: Secret) -> io::Result<Value> {
        self.connect()?;
        self.send(payload)
    }

    fn send(&mut self, payload: Secret) -> io::Result<Value> {
        let stream = self.stream.as_mut().expect("sent while connected");
        let bytes = payload.as_bytes();
        let mut frame = Vec::with_capacity(4 + bytes.len());
        frame.extend_from_slice(&(bytes.len() as u32).to_ne_bytes());
        frame.extend_from_slice(bytes);
        drop(payload);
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

    /// On the login screen nobody tells greetd's sign-in rules the way in
    /// advance, so they ask, and the way picked answers. While the reader
    /// listens they ask again every moment, and the first time says so. What
    /// they say while waiting for a key or card is passed on once.
    fn converse(&mut self, mut payload: Secret) -> io::Result<Reply> {
        loop {
            let reply = self.exchange(payload)?;
            if self.repeats(&reply) {
                payload = acknowledged()?;
                continue;
            }
            let Some((answer, listens)) = self.automatic(&reply) else {
                return Ok(reply);
            };
            payload = answered(answer.into_bytes())?;
            if listens && !std::mem::replace(&mut self.listening, true) {
                self.held = Some(payload);
                return Ok(Reply::Listening);
            }
        }
    }

    fn repeats(&mut self, reply: &Reply) -> bool {
        let Reply::Message { text, .. } = reply else {
            self.notice = None;
            return false;
        };
        let again = self.notice.as_ref() == Some(text);
        self.notice = Some(text.clone());
        again
    }

    fn automatic(&self, reply: &Reply) -> Option<(String, bool)> {
        let Reply::Question {
            text,
            secret: false,
        } = reply
        else {
            return None;
        };
        if self.mode.is_some() {
            return None;
        }
        let way = self.picked.way();
        match text.as_str() {
            WAY_QUESTION => Some((way, false)),
            FINGERPRINT_QUESTION if way == FINGERPRINT => Some((way, true)),
            FINGERPRINT_QUESTION => Some((PASSWORD.into(), false)),
            _ => None,
        }
    }

    fn exchange(&mut self, payload: Secret) -> io::Result<Reply> {
        let reply = self.request(payload);
        if reply.is_err() {
            self.stream = None;
            self.open = false;
        }
        let reply = reply?;
        Ok(match reply["type"].as_str() {
            Some("success") => {
                self.open = false;
                Reply::Success
            }
            Some("error") => {
                self.open = self.keeps_failed_sessions();
                Reply::Failed {
                    refused: reply["error_type"] == "auth_error",
                    why: reply["description"].as_str().unwrap_or_default().into(),
                }
            }
            Some("auth_message") => {
                let text = reply["auth_message"].as_str().unwrap_or_default().into();
                match reply["auth_message_type"].as_str() {
                    Some(kind @ ("secret" | "visible")) => Reply::Question {
                        text,
                        secret: kind == "secret",
                    },
                    kind => Reply::Message {
                        text,
                        error: kind == Some("error"),
                    },
                }
            }
            _ => {
                return Err(io::Error::other(
                    "the authenticator answered with something unknown",
                ));
            }
        })
    }
}

impl Exchange for Authenticator {
    fn begin(&mut self, user: &str, way: Option<&str>) -> io::Result<Reply> {
        self.cancel()?;
        self.open = true;
        self.listening = false;
        self.notice = None;
        self.picked.pick(way.unwrap_or(PASSWORD));
        let mode = way.filter(|way| *way != PASSWORD).or(self.mode);
        let begin = json!({ "type": "create_session", "username": user, "mode": mode });
        self.converse(Secret::new(serde_json::to_vec(&begin)?))
    }

    fn respond(&mut self, answer: Vec<u8>) -> io::Result<Reply> {
        self.converse(answered(answer)?)
    }

    fn acknowledge(&mut self) -> io::Result<Reply> {
        if let Some(held) = self.held.take() {
            return self.converse(held);
        }
        self.converse(acknowledged()?)
    }

    fn cancel(&mut self) -> io::Result<()> {
        self.held = None;
        if std::mem::take(&mut self.open) {
            self.request(Secret::new(serde_json::to_vec(
                &json!({ "type": "cancel_session" }),
            )?))?;
        }
        Ok(())
    }

    fn start_session(&mut self, command: &[String], environment: &[String]) -> io::Result<()> {
        let start = json!({ "type": "start_session", "cmd": command, "env": environment });
        match self.request(Secret::new(serde_json::to_vec(&start)?))?["type"].as_str() {
            Some("success") => Ok(()),
            _ => Err(io::Error::other("the session didn't start")),
        }
    }

    fn halt(&self) -> Halt {
        self.halt.clone()
    }
}

fn acknowledged() -> io::Result<Secret> {
    Ok(Secret::new(serde_json::to_vec(
        &json!({ "type": "post_auth_message_response" }),
    )?))
}

fn answered(mut answer: Vec<u8>) -> io::Result<Secret> {
    let mut message = Vec::with_capacity(answer.len() + 64);
    message.extend_from_slice(br#"{"type":"post_auth_message_response","response":"#);
    let written = serde_json::to_writer(&mut message, &String::from_utf8_lossy(&answer));
    forget(&mut answer);
    if let Err(error) = written {
        forget(&mut message);
        return Err(error.into());
    }
    message.push(b'}');
    Ok(Secret::new(message))
}
