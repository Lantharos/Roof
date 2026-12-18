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

#[derive(Default)]
struct Pending {
    ticket: Arc<()>,
    child: Option<Child>,
}

struct Child {
    pid: u32,
    updates: File,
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

    /// Shows a prompt once the screen is unlocked and gives back what it
    /// answered. `asked` goes to it as its first update, for what other
    /// programs shouldn't see in its arguments.
    pub(crate) async fn show(
        &self,
        request: &str,
        args: &[&str],
        asked: Option<&Value>,
    ) -> fdo::Result<Value> {
        let pending = Pending::default();
        let ticket = pending.ticket.clone();
        self.children().insert(request.to_owned(), pending);
        self.shield.unlocked().await;
        if !self
            .children()
            .get(request)
            .is_some_and(|p| Arc::ptr_eq(&ticket, &p.ticket))
        {
            return Ok(Value::Null);
        }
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
                .get_mut(request)
                .filter(|p| Arc::ptr_eq(&ticket, &p.ticket))
            else {
                return Ok(Value::Null);
            };
            pending.child = Some(Child {
                pid: child.id(),
                updates,
            });
        }
        let _shown = self.on_screen.show();
        let output = child.output().await;
        {
            let mut children = self.children();
            if children
                .get(request)
                .is_some_and(|p| Arc::ptr_eq(&ticket, &p.ticket))
            {
                children.remove(request);
            }
        }
        Ok(serde_json::from_slice(&output.map_err(failed)?.stdout).unwrap_or(Value::Null))
    }

    pub(crate) fn update(&self, request: &str, update: &Value) {
        if let Some(shown) = self
            .children()
            .get_mut(request)
            .and_then(|p| p.child.as_mut())
        {
            let _ = writeln!(shown.updates, "{update}");
        }
    }

    pub(crate) fn cancel(&self, request: &str) {
        if let Some(shown) = self.children().remove(request).and_then(|p| p.child)
            && let Some(pid) = Pid::from_raw(shown.pid as i32)
        {
            let _ = kill_process(pid, Signal::TERM);
        }
    }

    fn children(&self) -> std::sync::MutexGuard<'_, HashMap<String, Pending>> {
        self.children.lock().expect("the prompt list stays usable")
    }
}
