use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
use serde::Deserialize;
use serde_json::json;

use crate::inbox::{Message, Outbox};

#[derive(Deserialize)]
pub struct Spawn {
    argv: Vec<String>,
    cwd: Option<String>,
    #[serde(default)]
    env: HashMap<String, String>,
}

impl Spawn {
    pub fn program(&self) -> Option<&str> {
        self.argv.first().map(String::as_str)
    }
}

const STOP_GRACE: Timespec = Timespec {
    tv_sec: 2,
    tv_nsec: 0,
};

struct Running {
    process: OwnedFd,
    input: Option<mpsc::SyncSender<String>>,
}

#[derive(Default)]
pub struct Processes {
    running: HashMap<u64, Running>,
}

impl Processes {
    pub fn spawn(&mut self, outbox: &Outbox, id: u64, spawn: Spawn) {
        let Some((program, arguments)) = spawn.argv.split_first() else {
            return outbox.answer(id, Err("nothing to run".into()));
        };
        let mut command = Command::new(program);
        command
            .args(arguments)
            .envs(&spawn.env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        if let Some(cwd) = &spawn.cwd {
            command.current_dir(cwd);
        }
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => return outbox.answer(id, Err(error.to_string())),
        };
        let pid = Pid::from_child(&child);
        let process = match pidfd_open(pid, PidfdFlags::empty()) {
            Ok(process) => process,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return outbox.answer(id, Err(error.to_string()));
            }
        };
        let (sender, lines) = mpsc::sync_channel::<String>(512);
        let mut stdin = child.stdin.take().expect("piped");
        thread::spawn(move || {
            for line in lines {
                if stdin
                    .write_all(line.as_bytes())
                    .and_then(|()| stdin.write_all(b"\n"))
                    .is_err()
                {
                    break;
                }
            }
        });
        let stdout = child.stdout.take().expect("piped");
        let events = outbox.clone();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut read = Vec::new();
                match reader
                    .by_ref()
                    .take((8 << 20) + 1)
                    .read_until(b'\n', &mut read)
                {
                    Ok(0) => break,
                    Ok(n) if n <= 8 << 20 => {
                        let line = String::from_utf8_lossy(&read);
                        let line = line.trim_end_matches(['\r', '\n']);
                        let event = json!({ "line": line, "bytes": line.len() }).to_string();
                        if events.process_line(id, event) {
                            continue;
                        }
                    }
                    _ => {}
                }
                let _ = child.kill();
                break;
            }
            let status = child.wait().ok().and_then(|status| {
                status
                    .code()
                    .or_else(|| status.signal().map(|signal| 128 + signal))
            });
            events.send(Message::Event(id, json!({ "exit": status }).to_string()));
        });
        self.running.insert(
            id,
            Running {
                process,
                input: Some(sender),
            },
        );
        outbox.answer(id, Ok(json!(pid.as_raw_nonzero().get()).to_string()));
    }

    pub fn write(&mut self, id: u64, line: String) {
        if let Some(input) = self
            .running
            .get(&id)
            .and_then(|running| running.input.as_ref())
            && input.try_send(line).is_err()
        {
            self.stop(id);
        }
    }

    pub fn close(&mut self, id: u64) {
        if let Some(running) = self.running.get_mut(&id) {
            running.input = None;
        }
    }

    pub fn stop(&mut self, id: u64) {
        if let Some(running) = self.running.remove(&id) {
            let _ = pidfd_send_signal(&running.process, Signal::TERM);
            thread::spawn(move || {
                let mut ended = [PollFd::new(&running.process, PollFlags::IN)];
                if poll(&mut ended, Some(&STOP_GRACE)) == Ok(0) {
                    let _ = pidfd_send_signal(&running.process, Signal::KILL);
                }
            });
        }
    }

    pub fn exited(&mut self, id: u64) {
        self.running.remove(&id);
    }
}
