use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use async_process::{Command, Stdio};
use rustix::pipe::{PipeFlags, pipe_with};
use rustix::process::{Pid, Signal, kill_process};
use serde_json::Value;
use zbus::fdo;

struct Shown {
    pid: u32,
    updates: File,
}

pub(crate) struct Showing {
    program: PathBuf,
    children: Mutex<HashMap<String, Shown>>,
}

impl Showing {
    pub(crate) fn new(program: PathBuf) -> Self {
        Self {
            program,
            children: Mutex::default(),
        }
    }

    pub(crate) async fn show(&self, request: &str, args: &[&str]) -> fdo::Result<Value> {
        let failed = |error: std::io::Error| fdo::Error::Failed(error.to_string());
        let (heard, updates) =
            pipe_with(PipeFlags::CLOEXEC).map_err(|error| failed(error.into()))?;
        let child = Command::new(&self.program)
            .args(args)
            .stdin(Stdio::from(heard))
            .stdout(Stdio::piped())
            .spawn()
            .map_err(failed)?;
        self.children().insert(
            request.to_owned(),
            Shown {
                pid: child.id(),
                updates: updates.into(),
            },
        );
        let output = child.output().await;
        self.children().remove(request);
        Ok(serde_json::from_slice(&output.map_err(failed)?.stdout).unwrap_or(Value::Null))
    }

    pub(crate) fn update(&self, request: &str, update: &Value) {
        if let Some(shown) = self.children().get_mut(request) {
            let _ = writeln!(shown.updates, "{update}");
        }
    }

    pub(crate) fn cancel(&self, request: &str) {
        if let Some(pid) = self
            .children()
            .get(request)
            .and_then(|shown| Pid::from_raw(shown.pid as i32))
        {
            let _ = kill_process(pid, Signal::TERM);
        }
    }

    fn children(&self) -> std::sync::MutexGuard<'_, HashMap<String, Shown>> {
        self.children.lock().expect("the prompt list stays usable")
    }
}
