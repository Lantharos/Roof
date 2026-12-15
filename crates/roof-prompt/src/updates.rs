use std::io::{self, Read, Stdin};
use std::os::fd::{AsFd, BorrowedFd};

use adler::{Feed, Update};
use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};

pub(crate) struct Updates {
    stdin: Stdin,
    open: bool,
    pending: Vec<u8>,
}

impl Updates {
    pub(crate) fn listen() -> io::Result<Self> {
        let stdin = io::stdin();
        fcntl_setfl(&stdin, fcntl_getfl(&stdin)? | OFlags::NONBLOCK)?;
        Ok(Self {
            stdin,
            open: true,
            pending: Vec::new(),
        })
    }
}

impl Feed for Updates {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        self.open.then(|| self.stdin.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        let mut buffer = [0; 4096];
        loop {
            match self.stdin.lock().read(&mut buffer) {
                Ok(0) => {
                    self.open = false;
                    break;
                }
                Ok(read) => self.pending.extend_from_slice(&buffer[..read]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let Some(end) = self.pending.iter().rposition(|&byte| byte == b'\n') else {
            return Vec::new();
        };
        let complete: Vec<u8> = self.pending.drain(..=end).collect();
        String::from_utf8_lossy(&complete)
            .lines()
            .last()
            .map(|json| Update {
                topic: "choices",
                json: json.to_owned(),
            })
            .into_iter()
            .collect()
    }
}
