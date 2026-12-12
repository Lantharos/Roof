use std::env;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::PathBuf;
use std::process::{Child, Command};

use adler::{Feed, Update};
use rustix::process::{Pid, PidfdFlags, pidfd_open};

struct Running {
    child: Child,
    exited: OwnedFd,
}

pub(crate) struct Start {
    program: PathBuf,
    running: Option<Running>,
}

impl Start {
    pub(crate) fn new() -> std::io::Result<Self> {
        let program = env::current_exe()?.with_file_name("roof-start");
        Ok(Self {
            program,
            running: None,
        })
    }

    fn open(&mut self) {
        let Ok(child) = Command::new(&self.program).spawn() else {
            return;
        };
        let pid = Pid::from_child(&child);
        match pidfd_open(pid, PidfdFlags::NONBLOCK) {
            Ok(exited) => self.running = Some(Running { child, exited }),
            Err(_) => drop(child),
        }
    }

    fn close(&mut self) {
        if let Some(running) = &mut self.running {
            let _ = running.child.kill();
        }
    }
}

impl Feed for Start {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        self.running.as_ref().map(|running| running.exited.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        if let Some(mut running) = self.running.take() {
            match running.child.try_wait() {
                Ok(Some(_)) => {}
                _ => self.running = Some(running),
            }
        }
        vec![Update {
            topic: "start",
            json: self.running.is_some().to_string(),
        }]
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "start" {
            return false;
        }
        match json {
            "\"toggle\"" if self.running.is_some() => self.close(),
            "\"toggle\"" => self.open(),
            "\"close\"" => self.close(),
            _ => return false,
        }
        true
    }
}
