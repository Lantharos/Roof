use std::io;
use std::path::PathBuf;
use std::process::{Child, Command};

pub(crate) struct Dimmer {
    program: PathBuf,
    running: Option<Child>,
}

impl Dimmer {
    pub(crate) fn new(program: PathBuf) -> Self {
        Self {
            program,
            running: None,
        }
    }

    pub(crate) fn start(&mut self) -> io::Result<()> {
        if self.running.is_none() {
            self.running = Some(Command::new(&self.program).spawn()?);
        }
        Ok(())
    }

    pub(crate) fn stop(&mut self) -> io::Result<()> {
        if let Some(mut child) = self.running.take() {
            child.kill()?;
            child.wait()?;
        }
        Ok(())
    }
}
