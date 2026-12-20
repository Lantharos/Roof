use super::processes::{process_unit, stat_of};
use std::fs;
use std::os::unix::fs::MetadataExt;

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
    let program = fs::read_link(&proc).ok()?;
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
    let file = fs::metadata(&program).ok()?;
    let running = fs::metadata(proc).ok()?;
    if file.dev() != running.dev()
        || file.ino() != running.ino()
        || file.mode() & 0o022 != 0
        || process_unit(pid)? != unit
        || stat_of(pid)?.started != started
    {
        return None;
    }
    let revision = if file.uid() == 0 && program.starts_with("/usr") {
        String::from("system")
    } else if program.starts_with(std::env::home_dir()?) {
        format!("{}-{}-{}", file.ino(), file.ctime(), file.ctime_nsec())
    } else {
        return None;
    };
    Some((path.to_owned(), revision))
}
