use std::env;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::exchange::{Exchange, Halt, Reply};
use crate::secret::forget;

const SOCKET: &str = "/run/kestrel/authenticate";
const DEVELOPMENT_SOCKET: &str = "KESTREL_AUTHENTICATE_SOCK";
const LIMIT: usize = 64 * 1024;
const WAY_QUESTION: &str =
    "Sign in with (fingerprint/security-key/smart-card/recovery-key/password): ";
const FINGERPRINT_QUESTION: &str = "Touch the fingerprint reader, or type password: ";
const PASSWORD: &str = "password";

/// A conversation over greetd's protocol, with greetd itself on the login
/// screen or with Luft's authenticator for an account that's signed in.
pub struct Authenticator {
    socket: PathBuf,
    mode: Option<&'static str>,
    way: String,
    stream: Option<UnixStream>,
    open: bool,
    halt: Halt,
}

impl Authenticator {
    /// Luft's authenticator, which checks the account the caller runs as.
    /// `mode` is how it confirms when no other way is picked.
    pub fn signed_in(mode: &'static str) -> Self {
        let socket = env::var_os(DEVELOPMENT_SOCKET)
            .filter(|_| cfg!(debug_assertions))
            .map_or_else(|| SOCKET.into(), PathBuf::from);
        Self::at(socket, Some(mode))
    }

    /// greetd itself, listening at `socket` for the login screen it started.
    pub fn greetd(socket: PathBuf) -> Self {
        Self::at(socket, None)
    }

    fn at(socket: PathBuf, mode: Option<&'static str>) -> Self {
        Self {
            socket,
            mode,
            way: PASSWORD.into(),
            stream: None,
            open: false,
            halt: Halt::default(),
        }
    }

    fn request(&mut self, mut payload: Vec<u8>) -> io::Result<Value> {
        if self.stream.is_none() {
            let stream = UnixStream::connect(&self.socket)?;
            let reached = stream.try_clone()?;
            self.halt.reached(move || {
                let _ = reached.shutdown(Shutdown::Both);
            })?;
            self.stream = Some(stream);
        }
        let stream = self.stream.as_mut().expect("connected above");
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

    /// On the login screen nobody tells greetd's sign-in rules the way in
    /// advance, so they ask, and the way picked answers.
    fn converse(&mut self, payload: Vec<u8>) -> io::Result<Reply> {
        let reply = self.exchange(payload)?;
        let answer = match &reply {
            Reply::Question {
                text,
                secret: false,
            } if self.mode.is_none() => match text.as_str() {
                WAY_QUESTION => Some(self.way.clone()),
                FINGERPRINT_QUESTION if self.way == "fingerprint" => Some(self.way.clone()),
                FINGERPRINT_QUESTION => Some(PASSWORD.into()),
                _ => None,
            },
            _ => None,
        };
        match answer {
            Some(answer) => self.respond(answer.into_bytes()),
            None => Ok(reply),
        }
    }

    fn exchange(&mut self, payload: Vec<u8>) -> io::Result<Reply> {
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
                self.open = false;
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
        self.way = way.unwrap_or(PASSWORD).into();
        let mode = way.filter(|way| *way != PASSWORD).or(self.mode);
        let begin = json!({ "type": "create_session", "username": user, "mode": mode });
        self.converse(serde_json::to_vec(&begin)?)
    }

    fn respond(&mut self, mut answer: Vec<u8>) -> io::Result<Reply> {
        let mut message = Vec::with_capacity(answer.len() + 64);
        message.extend_from_slice(br#"{"type":"post_auth_message_response","response":"#);
        serde_json::to_writer(&mut message, &String::from_utf8_lossy(&answer))?;
        message.push(b'}');
        forget(&mut answer);
        self.converse(message)
    }

    fn acknowledge(&mut self) -> io::Result<Reply> {
        self.converse(serde_json::to_vec(
            &json!({ "type": "post_auth_message_response" }),
        )?)
    }

    fn cancel(&mut self) -> io::Result<()> {
        if std::mem::take(&mut self.open) {
            self.request(serde_json::to_vec(&json!({ "type": "cancel_session" }))?)?;
        }
        Ok(())
    }

    fn start_session(&mut self, command: &[String], environment: &[String]) -> io::Result<()> {
        let start = json!({ "type": "start_session", "cmd": command, "env": environment });
        match self.request(serde_json::to_vec(&start)?)?["type"].as_str() {
            Some("success") => Ok(()),
            _ => Err(io::Error::other("the session didn't start")),
        }
    }

    fn halt(&self) -> Halt {
        self.halt.clone()
    }
}
