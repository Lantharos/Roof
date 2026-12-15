use std::process::{Command, Stdio};
use std::thread;

pub(crate) fn write(key: &str, value: &str) {
    run(&["write", key, value]);
}

pub(crate) fn reset(key: &str) {
    run(&["reset", key]);
}

fn run(arguments: &[&str]) {
    match Command::new("dconf")
        .args(arguments)
        .stdin(Stdio::null())
        .spawn()
    {
        Ok(mut child) => {
            thread::spawn(move || child.wait());
        }
        Err(error) => eprintln!("roof-osd: the setting didn't change: {error}"),
    }
}
