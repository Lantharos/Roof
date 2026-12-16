use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use status::screencast;

use crate::failure::Failure;

pub(crate) enum Area {
    Screen,
    Display(String),
    Region([i32; 4]),
    OnDisplay(String, [i32; 4]),
}

pub(crate) struct Source {
    child: Child,
    pub(crate) serial: String,
}

impl Source {
    pub(crate) fn start(area: &Area, cursor: bool) -> Result<Self, Failure> {
        let mut command = Command::new(screencast::program());
        let numbers = |rect: &[i32; 4]| rect.map(|number| number.to_string());
        match area {
            Area::Screen => {}
            Area::Display(name) => {
                command.arg("--output").arg(name);
            }
            Area::Region(rect) => {
                command.arg("--region").args(numbers(rect));
            }
            Area::OnDisplay(name, rect) => {
                command.arg("--area").arg(name).args(numbers(rect));
            }
        }
        if cursor {
            command.arg("--cursor");
        }
        let mut child = command
            .arg("stream")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| Failure::recorder(format!("the screen can't be captured: {error}")))?;
        let mut line = String::new();
        let read =
            BufReader::new(child.stdout.take().expect("stdout is piped")).read_line(&mut line);
        let serial = line.split_whitespace().nth(1).map(str::to_owned);
        let mut source = Self {
            child,
            serial: String::new(),
        };
        match (read, serial) {
            (Ok(_), Some(serial)) => {
                source.serial = serial;
                Ok(source)
            }
            _ => Err(Failure::recorder("the screen can't be captured")),
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
