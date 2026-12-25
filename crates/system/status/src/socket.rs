use std::ffi::OsStr;
use std::fs::DirBuilder;
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::thread;
use std::time::Duration;

use rustix::fs::inotify::{self, CreateFlags, Reader, WatchFlags};

const SETTLE: Duration = Duration::from_millis(100);

/// Follows a service over its socket, and again each time the service went away. `follow` returns
/// when its connection ends, and whether it had one. Without one, the socket has to appear first.
pub fn follow(socket: &Path, mut follow: impl FnMut() -> bool) -> io::Result<()> {
    let (Some(folder), Some(name)) = (socket.parent(), socket.file_name()) else {
        return Err(io::ErrorKind::InvalidFilename.into());
    };
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let watch = inotify::init(CreateFlags::CLOEXEC)?;
    inotify::add_watch(&watch, folder, WatchFlags::CREATE | WatchFlags::MOVED_TO)?;
    loop {
        if !follow() {
            wait(&watch, name)?;
        }
        thread::sleep(SETTLE);
    }
}

fn wait(watch: &OwnedFd, name: &OsStr) -> io::Result<()> {
    let mut buffer = [MaybeUninit::uninit(); 4096];
    let mut events = Reader::new(watch, &mut buffer);
    loop {
        let event = events.next()?;
        if event
            .file_name()
            .is_some_and(|file| file.to_bytes() == name.as_bytes())
        {
            return Ok(());
        }
    }
}
