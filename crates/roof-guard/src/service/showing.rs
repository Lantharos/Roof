use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use async_process::{Command, Stdio};
use rustix::process::{Pid, Signal, kill_process};
use serde_json::Value;
use zbus::fdo;

pub(crate) struct Showing {
    program: PathBuf,
    children: Mutex<HashMap<String, u32>>,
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
        let child = Command::new(&self.program)
            .args(args)
            .stdout(Stdio::piped())
            .spawn()
            .map_err(failed)?;
        self.children().insert(request.to_owned(), child.id());
        let output = child.output().await;
        self.children().remove(request);
        Ok(serde_json::from_slice(&output.map_err(failed)?.stdout).unwrap_or(Value::Null))
    }

    pub(crate) fn cancel(&self, request: &str) {
        if let Some(pid) = self
            .children()
            .get(request)
            .and_then(|&pid| Pid::from_raw(pid as i32))
        {
            let _ = kill_process(pid, Signal::TERM);
        }
    }

    fn children(&self) -> std::sync::MutexGuard<'_, HashMap<String, u32>> {
        self.children.lock().expect("the prompt list stays usable")
    }
}
