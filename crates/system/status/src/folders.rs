use std::env;
use std::fs;
use std::path::PathBuf;

pub fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

pub fn runtime() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn special(name: &str) -> PathBuf {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"));
    let wanted = format!("XDG_{name}_DIR=");
    fs::read_to_string(config.join("user-dirs.dirs"))
        .ok()
        .and_then(|dirs| {
            dirs.lines()
                .find_map(|line| line.trim().strip_prefix(&wanted).map(str::to_owned))
        })
        .map(|value| value.trim_matches('"').to_owned())
        .map(|value| match value.strip_prefix("$HOME") {
            Some(rest) => home().join(rest.trim_start_matches('/')),
            None => PathBuf::from(value),
        })
        .filter(|folder| folder != &home())
        .unwrap_or_else(home)
}

pub struct LocalTime {
    pub date: String,
    pub time: String,
}

pub fn now() -> LocalTime {
    let seconds = unsafe { libc::time(std::ptr::null_mut()) };
    let mut broken = unsafe { std::mem::zeroed::<libc::tm>() };
    unsafe { libc::localtime_r(&seconds, &mut broken) };
    LocalTime {
        date: format!(
            "{:04}-{:02}-{:02}",
            broken.tm_year + 1900,
            broken.tm_mon + 1,
            broken.tm_mday
        ),
        time: format!(
            "{:02}-{:02}-{:02}",
            broken.tm_hour, broken.tm_min, broken.tm_sec
        ),
    }
}
