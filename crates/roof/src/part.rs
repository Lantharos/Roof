use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use rustix::process::Pid;

const CRASHES_ALLOWED: usize = 3;
const CRASH_WINDOW: Duration = Duration::from_secs(60);

pub(crate) struct Part {
    program: PathBuf,
    args: &'static [&'static str],
    child: Child,
    crashes: Vec<Instant>,
}

impl Part {
    pub(crate) fn start(program: PathBuf, args: &'static [&'static str]) -> io::Result<Self> {
        let child = Command::new(&program).args(args).spawn()?;
        Ok(Self {
            program,
            args,
            child,
            crashes: Vec::new(),
        })
    }

    pub(crate) fn pid(&self) -> Pid {
        Pid::from_child(&self.child)
    }

    pub(crate) fn runs(&self, program: &Path) -> bool {
        self.program == program
    }

    pub(crate) fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    pub(crate) fn restart(&mut self) -> io::Result<bool> {
        let now = Instant::now();
        self.crashes
            .retain(|crashed| now.duration_since(*crashed) < CRASH_WINDOW);
        self.crashes.push(now);
        if self.crashes.len() > CRASHES_ALLOWED {
            eprintln!(
                "roof: {} keeps stopping, so it stays stopped",
                self.program.display()
            );
            return Ok(false);
        }
        eprintln!(
            "roof: {} stopped, so it's starting again",
            self.program.display()
        );
        let mut command = Command::new(&self.program);
        if self.program.ends_with("roof-extensions") {
            command.env("ROOF_EXTENSIONS_RESTARTED", "1");
        }
        self.child = command.args(self.args).spawn()?;
        Ok(true)
    }
}
