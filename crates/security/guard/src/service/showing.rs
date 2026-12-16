use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_process::{Command, Stdio};
use rustix::pipe::{PipeFlags, pipe_with};
use rustix::process::{Pid, Signal, kill_process};
use serde_json::Value;
use zbus::fdo;

use crate::screensaver::Shield;

struct Shown {
    pid: u32,
    updates: File,
}

pub(crate) struct Showing {
    program: PathBuf,
    shield: Arc<Shield>,
    children: Mutex<HashMap<String, Option<Shown>>>,
    open: AtomicUsize,
}

struct Open<'a>(&'a AtomicUsize);

impl<'a> Open<'a> {
    fn new(open: &'a AtomicUsize) -> Self {
        open.fetch_add(1, Ordering::Relaxed);
        Self(open)
    }
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Showing {
    pub(crate) fn new(program: PathBuf, shield: Arc<Shield>) -> Self {
        Self {
            program,
            shield,
            children: Mutex::default(),
            open: AtomicUsize::new(0),
        }
    }

    pub(crate) fn prompting(&self) -> bool {
        self.open.load(Ordering::Relaxed) > 0
    }

    /// Shows a prompt once the screen is unlocked and gives back what it
    /// answered. `asked` goes to it as its first update, for what other
    /// programs shouldn't see in its arguments.
    pub(crate) async fn show(
        &self,
        request: &str,
        args: &[&str],
        asked: Option<&Value>,
    ) -> fdo::Result<Value> {
        self.children().insert(request.to_owned(), None);
        self.shield.unlocked().await;
        if !self.children().contains_key(request) {
            return Ok(Value::Null);
        }
        let failed = |error: std::io::Error| fdo::Error::Failed(error.to_string());
        let (heard, updates) =
            pipe_with(PipeFlags::CLOEXEC).map_err(|error| failed(error.into()))?;
        let mut updates = File::from(updates);
        if let Some(asked) = asked {
            writeln!(updates, "{asked}").map_err(failed)?;
        }
        let child = Command::new(&self.program)
            .args(args)
            .stdin(Stdio::from(heard))
            .stdout(Stdio::piped())
            .spawn()
            .map_err(failed)?;
        self.children().insert(
            request.to_owned(),
            Some(Shown {
                pid: child.id(),
                updates,
            }),
        );
        let _open = Open::new(&self.open);
        let output = child.output().await;
        self.children().remove(request);
        Ok(serde_json::from_slice(&output.map_err(failed)?.stdout).unwrap_or(Value::Null))
    }

    pub(crate) fn update(&self, request: &str, update: &Value) {
        if let Some(Some(shown)) = self.children().get_mut(request) {
            let _ = writeln!(shown.updates, "{update}");
        }
    }

    pub(crate) fn cancel(&self, request: &str) {
        let mut children = self.children();
        match children.get(request) {
            Some(Some(shown)) => {
                if let Some(pid) = Pid::from_raw(shown.pid as i32) {
                    let _ = kill_process(pid, Signal::TERM);
                }
            }
            Some(None) => {
                children.remove(request);
            }
            None => {}
        }
    }

    fn children(&self) -> std::sync::MutexGuard<'_, HashMap<String, Option<Shown>>> {
        self.children.lock().expect("the prompt list stays usable")
    }
}
