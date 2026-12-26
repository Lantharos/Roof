use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, getpid, getppid, set_parent_process_death_signal};

const CRASHES_ALLOWED: usize = 3;
const CRASH_WINDOW: Duration = Duration::from_secs(60);

pub(crate) struct Part {
    program: PathBuf,
    args: &'static [&'static str],
    child: Option<Child>,
    crashes: Vec<Instant>,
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
        Some("shell" | "keyboard" | "wallpaper" | "monument" | "ibus")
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

impl Part {
    pub(crate) fn start(program: PathBuf, args: &'static [&'static str]) -> io::Result<Self> {
        let mut start = command(&program);
        if program.ends_with("shell") {
            start.env("ROOF_SESSION_START", "1");
        }
        let child = start.args(args).spawn()?;
        Ok(Self {
            program,
            args,
            child: Some(child),
            crashes: Vec::new(),
        })
    }

    pub(crate) fn pid(&self) -> Option<Pid> {
        self.child.as_ref().map(Pid::from_child)
    }

    pub(crate) fn may_finish(&self) -> bool {
        self.program.ends_with("ibus")
    }

    pub(crate) fn exited(&mut self) {
        self.child = None;
    }

    pub(crate) fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    pub(crate) fn restart(&mut self) -> bool {
        let now = Instant::now();
        self.crashes
            .retain(|crashed| now.duration_since(*crashed) < CRASH_WINDOW);
        self.crashes.push(now);
        if self.crashes.len() > CRASHES_ALLOWED {
            eprintln!(
                "roof: {} keeps stopping, so it stays stopped",
                self.program.display()
            );
            return false;
        }
        eprintln!(
            "roof: {} stopped, so it's starting again",
            self.program.display()
        );
        std::thread::sleep(Duration::from_millis(150 * self.crashes.len() as u64));
        let mut command = command(&self.program);
        if self.program.ends_with("roof-extensions") {
            command.env("ROOF_EXTENSIONS_RESTARTED", "1");
        }
        match command.args(self.args).spawn() {
            Ok(child) => {
                self.child = Some(child);
                true
            }
            Err(error) => {
                eprintln!("roof: couldn't start {}: {error}", self.program.display());
                self.restart()
            }
        }
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        self.stop();
    }
}
