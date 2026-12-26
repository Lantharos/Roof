use std::io;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

pub enum Reply {
    Question {
        text: String,
        secret: bool,
    },
    Message {
        text: String,
        error: bool,
    },
    /// The fingerprint reader listens, on the login screen.
    Listening,
    Success,
    Failed {
        refused: bool,
        why: String,
    },
}

impl Reply {
    pub(crate) fn json(&self) -> Value {
        match self {
            Self::Question { text, secret } => {
                json!({ "kind": "question", "text": text, "secret": secret })
            }
            Self::Message { text, error } => {
                json!({ "kind": "message", "text": text, "error": error })
            }
            Self::Listening => json!({ "kind": "listening" }),
            Self::Success => json!({ "kind": "success" }),
            Self::Failed { refused, why } => {
                json!({ "kind": "failed", "refused": refused, "why": why })
            }
        }
    }
}

/// A session to start once someone has signed in, as the interface asks for
/// it with `{do: "start", command, environment}`.
pub(crate) struct SessionStart {
    pub(crate) command: Vec<String>,
    pub(crate) environment: Vec<String>,
}

impl SessionStart {
    pub(crate) fn asked(request: &Value) -> Option<Self> {
        let strings = |key: &str| -> Option<Vec<String>> {
            request[key]
                .as_array()?
                .iter()
                .map(|item| item.as_str().map(String::from))
                .collect()
        };
        Some(Self {
            command: strings("command").filter(|command| !command.is_empty())?,
            environment: strings("environment")?,
        })
    }

    pub(crate) fn on(self, exchange: &mut dyn Exchange) -> io::Result<()> {
        exchange.start_session(&self.command, &self.environment)
    }
}

type Stopping = Box<dyn FnMut() + Send>;

#[derive(Default)]
struct Halted {
    stopped: bool,
    cancelled: u64,
    stopping: Option<Stopping>,
}

/// Ends a conversation blocked on the system from another thread, such as a
/// fingerprint scan nobody makes, even one that hasn't reached the system yet.
#[derive(Clone, Default)]
pub struct Halt(Arc<Mutex<Halted>>);

impl Halt {
    pub fn stop(&self) {
        let mut halted = self.halted();
        halted.stopped = true;
        if let Some(stopping) = &mut halted.stopping {
            stopping();
        }
    }

    /// Ends the conversation `round` began, and keeps it from beginning when
    /// it hasn't yet.
    pub(crate) fn cancel(&self, round: u64) {
        self.halted().cancelled = round;
        self.stop();
    }

    /// Whether the conversation of `round` may begin.
    pub(crate) fn resume(&self, round: u64) -> bool {
        let mut halted = self.halted();
        let wanted = round > halted.cancelled;
        if wanted {
            halted.stopped = false;
        }
        wanted
    }

    pub(crate) fn release(&self) {
        self.halted().stopping = None;
    }

    pub(crate) fn stopped(&self) -> bool {
        self.halted().stopped
    }

    pub(crate) fn reached(&self, stopping: impl FnMut() + Send + 'static) -> io::Result<()> {
        let mut halted = self.halted();
        halted.stopping = Some(Box::new(stopping));
        if halted.stopped {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "stopped"));
        }
        Ok(())
    }

    fn halted(&self) -> std::sync::MutexGuard<'_, Halted> {
        self.0.lock().expect("never poisoned")
    }
}

/// One sign-in conversation with the system's rules: it asks questions, says
/// things along the way and ends in success or failure.
pub trait Exchange: Send + 'static {
    fn begin(&mut self, user: &str, way: Option<&str>) -> io::Result<Reply>;
    fn respond(&mut self, answer: Vec<u8>) -> io::Result<Reply>;
    fn acknowledge(&mut self) -> io::Result<Reply>;
    fn cancel(&mut self) -> io::Result<()>;
    /// Starts the session of the account this conversation just signed in.
    fn start_session(&mut self, command: &[String], environment: &[String]) -> io::Result<()>;
    fn halt(&self) -> Halt;
}
