use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::permissions::left_bus;
use async_process::{Command, Stdio};
use event_listener::Event;
use futures_lite::future;
use rustix::pipe::{PipeFlags, pipe_with};
use serde_json::Value;
use zbus::{Connection, fdo, message::Header};

use crate::screensaver::Shield;

struct Pending {
    cancelled: Arc<Event>,
    updates: Option<File>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancelled.notify(1);
    }
}

struct Ticket<'a> {
    showing: &'a Showing,
    request: &'a str,
    cancelled: Arc<Event>,
}

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        let mut children = self.showing.children();
        if children
            .get(self.request)
            .is_some_and(|p| Arc::ptr_eq(&p.cancelled, &self.cancelled))
        {
            children.remove(self.request);
        }
    }
}

pub(super) fn client_request(header: &Header<'_>, request: &str) -> fdo::Result<String> {
    let sender = header.sender().ok_or(zbus::Error::MissingField)?;
    let path = header.path().ok_or(zbus::Error::MissingField)?;
    Ok(format!("client:{sender}:{path}:{request}"))
}

pub(crate) struct Showing {
    program: PathBuf,
    shield: Arc<Shield>,
    children: Mutex<HashMap<String, Pending>>,
    on_screen: OnScreen,
}

/// How many prompts the guard has on screen, whichever part showed them,
/// for programs that stay away from the screen while one is.
#[derive(Clone, Default)]
pub(crate) struct OnScreen(Arc<AtomicUsize>);

/// Counts one prompt as on screen for as long as it lives.
pub(crate) struct Shown(OnScreen);

impl OnScreen {
    pub(crate) fn show(&self) -> Shown {
        self.0.fetch_add(1, Ordering::Relaxed);
        Shown(self.clone())
    }

    pub(crate) fn any(&self) -> bool {
        self.0.load(Ordering::Relaxed) > 0
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        (self.0).0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Showing {
    pub(crate) fn new(program: PathBuf, shield: Arc<Shield>, on_screen: OnScreen) -> Self {
        Self {
            program,
            shield,
            children: Mutex::default(),
            on_screen,
        }
    }

    pub(super) async fn review(&self, asked: &Value) -> std::io::Result<Value> {
        use futures_lite::io::AsyncWriteExt;
        let mut child = Command::new(&self.program)
            .arg("review")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let _shown = self.on_screen.show();
        let mut input = child.stdin.take().expect("piped prompt input");
        input.write_all(asked.to_string().as_bytes()).await?;
        drop(input);
        let output = child.output().await?;
        Ok(serde_json::from_slice(&output.stdout).unwrap_or(Value::Null))
    }

    pub(crate) fn prompting(&self) -> bool {
        self.on_screen.any()
    }

    pub(super) async fn show_for(
        &self,
        header: &Header<'_>,
        bus: &Connection,
        request: &str,
        args: &[&str],
        asked: Option<&Value>,
    ) -> fdo::Result<Value> {
        let key = client_request(header, request)?;
        let sender = header.sender().expect("checked by client_request");
        future::or(self.show(&key, args, asked), async {
            left_bus(bus, sender.as_str()).await;
            Ok(Value::Null)
        })
        .await
    }

    /// Shows a prompt once the screen is unlocked and gives back what it
    /// answered, nothing if it was cancelled, or an error if it ended before
    /// anyone answered. `asked` goes to it as its first update, for what other
    /// programs shouldn't see in its arguments.
    pub(crate) async fn show(
        &self,
        request: &str,
        args: &[&str],
        asked: Option<&Value>,
    ) -> fdo::Result<Value> {
        let cancelled = Arc::new(Event::new());
        let listener = cancelled.listen();
        self.children().insert(
            request.to_owned(),
            Pending {
                cancelled: cancelled.clone(),
                updates: None,
            },
        );
        let ticket = Ticket {
            showing: self,
            request,
            cancelled,
        };
        future::or(
            async {
                listener.await;
                Ok(Value::Null)
            },
            self.run(&ticket, args, asked),
        )
        .await
    }

    async fn run(
        &self,
        ticket: &Ticket<'_>,
        args: &[&str],
        asked: Option<&Value>,
    ) -> fdo::Result<Value> {
        self.shield.unlocked().await;
        let failed = |error: std::io::Error| fdo::Error::Failed(error.to_string());
        let (heard, updates) =
            pipe_with(PipeFlags::CLOEXEC).map_err(|error| failed(error.into()))?;
        let mut updates = File::from(updates);
        let child = Command::new(&self.program)
            .args(args)
            .stdin(Stdio::from(heard))
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(failed)?;
        if let Some(asked) = asked {
            writeln!(updates, "{asked}").map_err(failed)?;
        }
        {
            let mut children = self.children();
            let Some(pending) = children
                .get_mut(ticket.request)
                .filter(|p| Arc::ptr_eq(&ticket.cancelled, &p.cancelled))
            else {
                return Ok(Value::Null);
            };
            pending.updates = Some(updates);
        }
        let _shown = self.on_screen.show();
        let mut output = child.output().await.map_err(failed)?;
        let answered = serde_json::from_slice(&output.stdout);
        forget(&mut output.stdout);
        answered.map_err(|_| fdo::Error::Failed("the prompt ended without an answer".into()))
    }

    pub(crate) fn update(&self, request: &str, update: &Value) {
        let updates = self
            .children()
            .get(request)
            .and_then(|p| p.updates.as_ref())
            .and_then(|file| file.try_clone().ok());
        if let Some(mut updates) = updates {
            let _ = writeln!(updates, "{update}");
        }
    }

    pub(crate) fn cancel(&self, request: &str) {
        self.children().remove(request);
    }

    fn children(&self) -> std::sync::MutexGuard<'_, HashMap<String, Pending>> {
        self.children.lock().expect("the prompt list stays usable")
    }
}

pub(crate) fn forget(secret: &mut [u8]) {
    for byte in secret.iter_mut() {
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
    std::sync::atomic::compiler_fence(Ordering::SeqCst);
}
