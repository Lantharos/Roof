use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use rustix::process::{
    Pid, PidfdFlags, Signal, getpid, getppid, kill_process, pidfd_open,
    set_parent_process_death_signal,
};

const UNAVAILABLE: i32 = 69;
const RESTART_DELAYS: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(5),
    Duration::from_secs(20),
];
const STABLE_AFTER: Duration = Duration::from_secs(120);

struct Running {
    child: Child,
    exited: OwnedFd,
    started: Instant,
}

impl Running {
    fn start(program: &PathBuf, uri: &str) -> io::Result<Self> {
        let mut command = Command::new(program);
        command.arg(uri);
        let wallpaper = getpid();
        unsafe {
            command.pre_exec(move || {
                set_parent_process_death_signal(Some(Signal::TERM))?;
                if getppid() != Some(wallpaper) {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                Ok(())
            });
        }
        let child = command.spawn()?;
        let pid = Pid::from_child(&child);
        Ok(Self {
            exited: pidfd_open(pid, PidfdFlags::empty())?,
            child,
            started: Instant::now(),
        })
    }

    fn stop(&self) {
        let _ = kill_process(Pid::from_child(&self.child), Signal::TERM);
    }

    fn finished(&mut self) -> Option<std::process::ExitStatus> {
        self.child.try_wait().ok().flatten()
    }
}

pub(crate) struct Player {
    program: PathBuf,
    uri: String,
    running: Option<Running>,
    stopping: Vec<Running>,
    failures: usize,
    restart_at: Option<Instant>,
}

impl Player {
    pub(crate) fn new(program: PathBuf) -> Self {
        Self {
            program,
            uri: String::new(),
            running: None,
            stopping: Vec::new(),
            failures: 0,
            restart_at: None,
        }
    }

    pub(crate) fn play(&mut self, uri: &str) -> io::Result<()> {
        if self.uri == uri {
            return Ok(());
        }
        if let Some(running) = self.running.take() {
            running.stop();
            self.stopping.push(running);
        }
        self.uri = uri.to_owned();
        self.failures = 0;
        self.restart_at = None;
        self.start()
    }

    fn start(&mut self) -> io::Result<()> {
        if !self.uri.is_empty() {
            self.running = Some(Running::start(&self.program, &self.uri)?);
        }
        Ok(())
    }

    pub(crate) fn fds(&self) -> impl Iterator<Item = BorrowedFd<'_>> {
        self.running
            .iter()
            .chain(&self.stopping)
            .map(|running| running.exited.as_fd())
    }

    pub(crate) fn reap(&mut self) {
        self.stopping
            .retain_mut(|running| running.finished().is_none());
        let Some(running) = &mut self.running else {
            return;
        };
        let Some(status) = running.finished() else {
            return;
        };
        let lasted = running.started.elapsed();
        self.running = None;
        if status.code() == Some(UNAVAILABLE) {
            eprintln!("wallpaper: live wallpapers can't play here, so the still frame stays");
            return;
        }
        if lasted >= STABLE_AFTER {
            self.failures = 0;
        }
        match RESTART_DELAYS.get(self.failures) {
            Some(delay) => self.restart_at = Some(Instant::now() + *delay),
            None => eprintln!(
                "wallpaper: the live wallpaper {} keeps stopping, so its still frame stays",
                self.uri
            ),
        }
        self.failures += 1;
    }

    pub(crate) fn due(&self) -> Option<Instant> {
        self.restart_at
    }

    pub(crate) fn restart_if_due(&mut self) -> io::Result<()> {
        if self.restart_at.is_some_and(|at| at <= Instant::now()) {
            self.restart_at = None;
            self.start()?;
        }
        Ok(())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        if let Some(running) = self.running.take() {
            running.stop();
        }
        for running in self.stopping.drain(..) {
            running.stop();
        }
    }
}
