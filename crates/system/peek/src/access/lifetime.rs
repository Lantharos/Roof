use async_io::Async;
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};

use super::processes::populated;

/// Resolves once no process is left in `unit`.
pub(crate) async fn ended(unit: String) {
    let Ok(watch) = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK) else {
        return;
    };
    let events = format!("/sys/fs/cgroup{unit}/cgroup.events");
    if inotify::add_watch(&watch, events, WatchFlags::MODIFY).is_err() {
        return;
    }
    let Ok(watch) = Async::new(watch) else {
        return;
    };
    let mut drained = [0; 256];
    while populated(&unit) {
        if watch.readable().await.is_err() {
            return;
        }
        while rustix::io::read(watch.get_ref(), &mut drained).is_ok_and(|read| read > 0) {}
    }
}
