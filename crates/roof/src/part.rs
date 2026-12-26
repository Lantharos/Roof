use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use rustix::process::{
    Pid, PidfdFlags, Signal, getpid, getppid, pidfd_open, set_parent_process_death_signal,
};

const FIRST_DELAY: Duration = Duration::from_millis(250);
const LONGEST_DELAY: Duration = Duration::from_secs(30);
const STEADY: Duration = Duration::from_secs(60);

pub(crate) struct Part {
    program: PathBuf,
    args: &'static [&'static str],
    may_finish: bool,
    started: bool,
    failures: u32,
    state: State,
}

enum State {
    Running {
        child: Child,
        exited: OwnedFd,
        since: Instant,
    },
    Waiting(Instant),
    Finished,
}

fn command(program: &Path) -> Command {
    let mut command = Command::new(program);
    let supervisor = getpid();
    unsafe {
        command.pre_exec(move || {
            set_parent_process_death_signal(Some(Signal::TERM))?;
            if getppid() != Some(supervisor) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            Ok(())
        });
    }
    if matches!(
        program.file_name().and_then(|name| name.to_str()),
        Some("shell" | "keyboard" | "wallpaper" | "monument" | "ibus-ui-gtk3")
    ) {
        if program.ends_with("shell")
            && let Some(display) = std::env::var_os("DISPLAY")
        {
            command.env("ROOF_X11_DISPLAY", display);
        }
        command.env_remove("DISPLAY");
    }
    command
}

fn delay(failures: u32) -> Duration {
    match failures {
        0 => Duration::ZERO,
        _ => FIRST_DELAY
            .saturating_mul(1 << (failures - 1).min(16))
            .min(LONGEST_DELAY),
    }
}

impl Part {
    pub(crate) fn lasting(program: PathBuf) -> Self {
        Self {
            program,
            args: &[],
            may_finish: false,
            started: false,
            failures: 0,
            state: State::Waiting(Instant::now()),
        }
    }

    pub(crate) fn finishing(program: PathBuf, args: &'static [&'static str]) -> Self {
        let mut part = Self::lasting(program).with(args);
        part.may_finish = true;
        part
    }

    pub(crate) fn with(mut self, args: &'static [&'static str]) -> Self {
        self.args = args;
        self
    }

    pub(crate) fn runs(&self, program: &str) -> bool {
        self.program == Path::new(program)
    }

    pub(crate) fn exited(&self) -> Option<BorrowedFd<'_>> {
        match &self.state {
            State::Running { exited, .. } => Some(exited.as_fd()),
            _ => None,
        }
    }

    pub(crate) fn due(&self) -> Option<Instant> {
        match self.state {
            State::Waiting(due) => Some(due),
            _ => None,
        }
    }

    pub(crate) fn finished(&self) -> bool {
        matches!(self.state, State::Finished)
    }

    pub(crate) fn failures(&self) -> u32 {
        self.failures
    }

    pub(crate) fn start(&mut self) {
        let mut command = command(&self.program);
        command.args(self.args);
        if self.started {
            if self.program.ends_with("roof-extensions") {
                command.env("ROOF_EXTENSIONS_RESTARTED", "1");
            }
        } else if self.program.ends_with("shell") {
            command.env("ROOF_SESSION_START", "1");
        }
        let running = command.spawn().and_then(|mut child| {
            match pidfd_open(Pid::from_child(&child), PidfdFlags::empty()) {
                Ok(exited) => Ok((child, exited)),
                Err(error) => {
                    child.kill()?;
                    child.wait()?;
                    Err(error.into())
                }
            }
        });
        match running {
            Ok((child, exited)) => {
                self.started = true;
                self.state = State::Running {
                    child,
                    exited,
                    since: Instant::now(),
                };
            }
            Err(error) => {
                eprintln!("roof: {} didn't start: {error}", self.program.display());
                self.retry();
            }
        }
    }

    pub(crate) fn reap(&mut self) -> io::Result<()> {
        let State::Running { child, since, .. } = &mut self.state else {
            return Ok(());
        };
        let Some(status) = child.try_wait()? else {
            return Ok(());
        };
        if since.elapsed() >= STEADY {
            self.failures = 0;
        }
        if self.may_finish && status.success() {
            self.state = State::Finished;
            return Ok(());
        }
        eprintln!(
            "roof: {} stopped, so it's starting again",
            self.program.display()
        );
        self.retry();
        Ok(())
    }

    fn retry(&mut self) {
        self.state = State::Waiting(Instant::now() + delay(self.failures));
        self.failures += 1;
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        if let State::Running { child, .. } = &mut self.state {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_that_keeps_failing_is_tried_less_often_but_always_again() {
        assert_eq!(delay(0), Duration::ZERO);
        assert_eq!(delay(2), FIRST_DELAY * 2);
        assert_eq!(delay(u32::MAX), LONGEST_DELAY);
    }
}
