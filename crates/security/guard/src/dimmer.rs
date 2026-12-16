use std::io;
use std::path::PathBuf;
use std::process::{Child, Command};

pub(crate) struct Dimmer {
    program: PathBuf,
    args: &'static [&'static str],
    running: Option<Child>,
}

impl Dimmer {
    pub(crate) fn new(program: PathBuf, args: &'static [&'static str]) -> Self {
        Self {
            program,
            args,
            running: None,
        }
    }

    pub(crate) fn start(&mut self) -> io::Result<bool> {
        if self.running.is_some() {
            return Ok(false);
        }
        self.running = Some(Command::new(&self.program).args(self.args).spawn()?);
        Ok(true)
    }

    pub(crate) fn stop(&mut self) -> io::Result<bool> {
        let Some(mut child) = self.running.take() else {
            return Ok(false);
        };
        child.kill()?;
        child.wait()?;
        Ok(true)
    }
}
