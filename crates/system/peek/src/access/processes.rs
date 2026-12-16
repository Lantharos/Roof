use std::fs;

const UNIT_SUFFIXES: [&str; 2] = [".scope", ".service"];

pub(crate) struct Stat {
    pub(crate) parent: u32,
    pub(crate) started: u64,
}

pub(crate) fn cgroup_of(process: &str) -> Option<String> {
    fs::read_to_string(format!("/proc/{process}/cgroup"))
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
        .map(str::to_owned)
}

pub(crate) fn stat_of(pid: u32) -> Option<Stat> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let fields: Vec<&str> = stat[stat.rfind(')')? + 2..].split(' ').collect();
    Some(Stat {
        parent: fields.get(1)?.parse().ok()?,
        started: fields.get(19)?.parse().ok()?,
    })
}

fn unit_of(cgroup: &str) -> Option<String> {
    let mut parts: Vec<&str> = cgroup.split('/').collect();
    while let Some(last) = parts.last() {
        if UNIT_SUFFIXES.iter().any(|suffix| last.ends_with(suffix)) {
            return Some(parts.join("/"));
        }
        parts.pop();
    }
    None
}

pub(crate) fn unit_name(unit: &str) -> &str {
    unit.rsplit('/').next().unwrap_or(unit)
}

pub(crate) fn populated(unit: &str) -> bool {
    fs::read_to_string(format!("/sys/fs/cgroup{unit}/cgroup.events"))
        .is_ok_and(|events| events.lines().any(|line| line == "populated 1"))
}

pub(crate) fn process_unit(pid: u32) -> Option<String> {
    unit_of(&cgroup_of(&pid.to_string())?)
}
