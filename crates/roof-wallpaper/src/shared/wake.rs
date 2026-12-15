use std::io::ErrorKind;
use std::os::fd::AsFd;

use wayland_client::backend::{ReadEventsGuard, WaylandError};

pub fn read_events(guard: ReadEventsGuard) -> Result<(), WaylandError> {
    match guard.read() {
        Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => Ok(()),
        read => read.map(|_| ()),
    }
}

pub fn drain(fd: impl AsFd) {
    let mut buffer = [0u8; 256];
    while rustix::io::read(&fd, &mut buffer).is_ok_and(|read| read > 0) {}
}
