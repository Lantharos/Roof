use std::fs;
use std::os::fd::AsFd;
use std::path::Path;

use luft_identity::caller::{self, Caller};
use luft_identity::program;
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use serde_json::{Value, json};

const FURTHEST_LAUNCHER: usize = 8;
const SHELLS: [&str; 9] = [
    "bash", "sh", "zsh", "fish", "dash", "env", "nohup", "timeout", "sudo",
];

/// What runs the process asking and the ones that started it, nearest
/// launcher first and the process itself last, each an app its sandbox names
/// or a program, so the interface can tell which app asked.
pub(super) fn launchers(subject: u32) -> Vec<Value> {
    let mut found = parents(subject);
    found.extend(identify(subject));
    found
}

pub(crate) fn parents(subject: u32) -> Vec<Value> {
    let mut found = Vec::new();
    let mut current = parent_of(subject);
    for _ in 0..FURTHEST_LAUNCHER {
        let Some(pid) = current else { break };
        let Some(identity) = identify(pid) else { break };
        if !is_shell(&identity) {
            found.push(identity);
        }
        current = parent_of(pid);
    }
    found
}

fn is_shell(identity: &Value) -> bool {
    identity["program"]
        .as_str()
        .and_then(|program| Path::new(program).file_name()?.to_str())
        .is_some_and(|name| SHELLS.contains(&name))
}

fn identify(pid: u32) -> Option<Value> {
    let pidfd = pidfd_open(Pid::from_raw(pid as i32)?, PidfdFlags::empty()).ok()?;
    match caller::sandboxed(pidfd.as_fd()) {
        Caller::App(app) => Some(json!({ "app": app })),
        Caller::You => {
            let program = program::installed_path(pidfd.as_fd())
                .or_else(|| fs::read_link(format!("/proc/{pid}/exe")).ok())?;
            (caller::pid_of(pidfd.as_fd()) == Some(pid)).then(|| json!({ "program": program }))
        }
        Caller::Unknown => None,
    }
}

fn parent_of(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after_name = &stat[stat.rfind(") ")? + 2..];
    let parent: u32 = after_name.split(' ').nth(1)?.parse().ok()?;
    (parent > 1).then_some(parent)
}
