use super::processes::{process_unit, stat_of};
use luft_identity::program;
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use std::fs;
use std::os::fd::AsFd;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Caller {
    pub(crate) unit: String,
    pub(crate) app: Option<String>,
    pub(crate) revision: String,
}

pub(crate) fn identify(pid: u32) -> Option<Caller> {
    let unit = process_unit(pid).filter(|unit| !unit.ends_with("/init.scope"))?;
    let mut leader = pid;
    while let Some(parent) = stat_of(leader).map(|stat| stat.parent) {
        if parent <= 1 || process_unit(parent).as_ref() != Some(&unit) {
            break;
        }
        leader = parent;
    }
    let (app, revision) = origin(leader, &unit).unzip();
    Some(Caller {
        unit,
        app,
        revision: revision.unwrap_or_default(),
    })
}

fn origin(pid: u32, unit: &str) -> Option<(String, String)> {
    let started = stat_of(pid)?.started;
    let proc = format!("/proc/{pid}/exe");
    let pidfd = pidfd_open(Pid::from_raw(pid as i32)?, PidfdFlags::empty()).ok()?;
    let installed = program::installed_path(pidfd.as_fd());
    let program = match &installed {
        Some(installed) => installed.clone(),
        None => fs::read_link(&proc).ok()?,
    };
    let path = program.to_str()?;
    if !program.is_absolute()
        || matches!(
            program.file_name()?.to_str()?,
            "tandem"
                | "sh"
                | "bash"
                | "zsh"
                | "fish"
                | "python"
                | "python3"
                | "node"
                | "bun"
                | "deno"
                | "env"
                | "ruby"
                | "perl"
        )
        || path.contains([
            '\u{202e}', '\u{202d}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
        ])
        || path.chars().any(char::is_control)
    {
        return None;
    }
    let revision = if installed.is_some() {
        String::from("system")
    } else {
        home_revision(&program, &proc)?
    };
    (process_unit(pid)? == unit && stat_of(pid)?.started == started)
        .then(|| (path.to_owned(), revision))
}

fn home_revision(program: &Path, proc: &str) -> Option<String> {
    let file = fs::metadata(program).ok()?;
    let running = fs::metadata(proc).ok()?;
    (program.starts_with(std::env::home_dir()?)
        && file.dev() == running.dev()
        && file.ino() == running.ino()
        && file.mode() & 0o022 == 0)
        .then(|| format!("{}-{}-{}", file.ino(), file.ctime(), file.ctime_nsec()))
}
