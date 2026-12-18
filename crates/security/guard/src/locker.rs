use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use rustix::io::{FdFlags, fcntl_setfd};
use rustix::pipe::{PipeFlags, pipe_with};
use rustix::process::{Pid, PidfdFlags, pidfd_open};

const READY_FD: &str = "LOCK_READY_FD";
const DARK: &str = "ROOF_LOCK_DARK";
const STEADY: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_secs(1);

struct Running {
    child: Child,
    exited: OwnedFd,
    ready: Option<OwnedFd>,
    started: Instant,
}

pub(crate) enum Ended {
    Unlocked,
    Crashed,
}

pub(crate) struct Locker {
    program: PathBuf,
    running: Option<Running>,
    respawn_at: Option<Instant>,
    sleep: Option<OwnedFd>,
}

impl Locker {
    pub(crate) fn new(program: PathBuf) -> Self {
        Self {
            program,
            running: None,
            respawn_at: None,
            sleep: None,
        }
    }

    pub(crate) fn engaged(&self) -> bool {
        self.running.is_some() || self.respawn_at.is_some()
    }

    pub(crate) fn lock(&mut self, dark: bool) -> io::Result<()> {
        if self.running.is_some() {
            return Ok(());
        }
        self.respawn_at = None;
        let (ready, announce) = pipe_with(PipeFlags::CLOEXEC)?;
        let announce_raw = announce.as_raw_fd();
        let mut command = Command::new(&self.program);
        command.env(READY_FD, announce_raw.to_string());
        if dark {
            command.env(DARK, "1");
        }
        unsafe {
            command.pre_exec(move || {
                let fd = BorrowedFd::borrow_raw(announce_raw);
                fcntl_setfd(fd, FdFlags::empty()).map_err(io::Error::from)
            });
        }
        let child = command.spawn()?;
        drop(announce);
        let pid = Pid::from_child(&child);
        self.running = Some(Running {
            exited: pidfd_open(pid, PidfdFlags::empty())?,
            child,
            ready: Some(ready),
            started: Instant::now(),
        });
        Ok(())
    }

    pub(crate) fn hold_sleep_until_locked(&mut self, inhibitor: OwnedFd) {
        let locking = self
            .running
            .as_ref()
            .is_some_and(|running| running.ready.is_some());
        if locking || self.respawn_at.is_some() {
            self.sleep = Some(inhibitor);
        }
    }

    pub(crate) fn ready_fd(&self) -> Option<BorrowedFd<'_>> {
        self.running.as_ref()?.ready.as_ref().map(AsFd::as_fd)
    }

    pub(crate) fn exited_fd(&self) -> Option<BorrowedFd<'_>> {
        self.running.as_ref().map(|running| running.exited.as_fd())
    }

    pub(crate) fn hear_ready(&mut self) -> bool {
        let Some(ready) = self
            .running
            .as_mut()
            .and_then(|running| running.ready.take())
        else {
            return false;
        };
        let mut announced = [0u8; 1];
        let locked = rustix::io::read(&ready, &mut announced).is_ok_and(|read| read > 0);
        if locked {
            self.sleep = None;
        }
        locked
    }

    pub(crate) fn reap(&mut self) -> io::Result<Ended> {
        let mut running = self.running.take().expect("only a running locker exits");
        if running.child.wait()?.success() {
            self.sleep = None;
            return Ok(Ended::Unlocked);
        }
        let delay = if running.started.elapsed() < STEADY {
            RETRY
        } else {
            Duration::ZERO
        };
        self.respawn_at = Some(Instant::now() + delay);
        Ok(Ended::Crashed)
    }

    pub(crate) fn respawn_in(&self) -> Option<Duration> {
        self.respawn_at
            .map(|at| at.saturating_duration_since(Instant::now()))
    }

    pub(crate) fn respawn_if_due(&mut self) -> io::Result<()> {
        if self.respawn_in() == Some(Duration::ZERO) {
            self.lock(false)?;
        }
        Ok(())
    }
}
