use std::io;
use std::path::Path;

use async_process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use futures_lite::StreamExt;
use futures_lite::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use serde_json::{Value, json};

/// The prompt on screen, which hears what changes over its standard input
/// and says what the person did over its standard output, a line of JSON
/// each, until it's closed.
pub(super) struct Dialog {
    _child: Child,
    input: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
}

impl Dialog {
    pub(super) async fn open(program: &Path, shown: &Value) -> io::Result<Self> {
        let mut child = Command::new(program)
            .arg("keyring")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let input = child.stdin.take().expect("its input is piped");
        let output = BufReader::new(child.stdout.take().expect("its output is piped")).lines();
        let mut dialog = Self {
            _child: child,
            input,
            output,
        };
        dialog.tell(&json!({ "show": shown })).await;
        Ok(dialog)
    }

    pub(super) async fn tell(&mut self, update: &Value) {
        let _ = self.input.write_all(format!("{update}\n").as_bytes()).await;
        let _ = self.input.flush().await;
    }

    /// What the person did next, or nothing once the prompt is gone.
    pub(super) async fn hear(&mut self) -> Option<Value> {
        while let Some(Ok(line)) = self.output.next().await {
            if let Ok(said) = serde_json::from_str(&line) {
                return Some(said);
            }
        }
        None
    }
}
