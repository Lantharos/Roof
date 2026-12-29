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
const STEADY: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_secs(1);

#[derive(PartialEq)]
enum Phase {
    Starting,
    Locked,
    Lifting,
}

struct Running {
    child: Child,
    exited: OwnedFd,
    progress: Option<OwnedFd>,
    phase: Phase,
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
    again: bool,
}

impl Locker {
    pub(crate) fn new(program: PathBuf) -> Self {
        Self {
            program,
            running: None,
            respawn_at: None,
            again: false,
        }
    }

    pub(crate) fn engaged(&self) -> bool {
        self.running.is_some() || self.respawn_at.is_some()
    }

    /// Shows the lock screen, or shows it again as soon as one that is
    /// already lifting has gone.
    pub(crate) fn lock(&mut self) -> io::Result<()> {
        if let Some(running) = &self.running {
            self.again |= running.phase == Phase::Lifting;
            return Ok(());
        }
        self.respawn_at = None;
        let (progress, announce) = pipe_with(PipeFlags::CLOEXEC)?;
        let announce_raw = announce.as_raw_fd();
        let mut command = Command::new(&self.program);
        command.env(READY_FD, announce_raw.to_string());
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
            progress: Some(progress),
            phase: Phase::Starting,
            started: Instant::now(),
        });
        Ok(())
    }

    pub(crate) fn starting(&self) -> bool {
        let starting = self
            .running
            .as_ref()
            .is_some_and(|running| running.phase == Phase::Starting && running.progress.is_some());
        starting || self.again || self.respawn_at.is_some()
    }

    pub(crate) fn progress_fd(&self) -> Option<BorrowedFd<'_>> {
        self.running.as_ref()?.progress.as_ref().map(AsFd::as_fd)
    }

    pub(crate) fn exited_fd(&self) -> Option<BorrowedFd<'_>> {
        self.running.as_ref().map(|running| running.exited.as_fd())
    }

    /// Hears that the lock screen holds, and later that it lifts, and gives
    /// back whether it just started to hold.
    pub(crate) fn hear_progress(&mut self) -> bool {
        let Some(running) = &mut self.running else {
            return false;
        };
        let mut announced = [0u8; 1];
        let told = running
            .progress
            .as_ref()
            .is_some_and(|fd| rustix::io::read(fd, &mut announced).is_ok_and(|read| read > 0));
        if !told {
            running.progress = None;
            return false;
        }
        let locked = running.phase == Phase::Starting;
        if locked {
            running.phase = Phase::Locked;
        } else {
            running.phase = Phase::Lifting;
        }
        locked
    }

    pub(crate) fn reap(&mut self) -> io::Result<Ended> {
        let mut running = self.running.take().expect("only a running locker exits");
        let again = std::mem::take(&mut self.again);
        if running.child.wait()?.success() {
            if again {
                self.respawn_at = Some(Instant::now());
            }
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
            self.lock()?;
        }
        Ok(())
    }
}
