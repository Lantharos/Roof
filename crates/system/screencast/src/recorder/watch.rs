use std::os::fd::OwnedFd;
use std::path::Path;
use std::thread;

use gstreamer as gst;
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};

pub(crate) const REMOVED: &str = "removed";

pub(crate) struct FileWatch {
    inotify: OwnedFd,
    watch: i32,
}

impl FileWatch {
    pub(crate) fn start(file: &Path, bus: gst::Bus) -> Option<Self> {
        let inotify = inotify::init(CreateFlags::CLOEXEC).ok()?;
        let watch = inotify::add_watch(
            &inotify,
            file,
            WatchFlags::DELETE_SELF | WatchFlags::MOVE_SELF,
        )
        .ok()?;
        let reading = inotify.try_clone().ok()?;
        thread::Builder::new()
            .name("screencast-file".into())
            .spawn(move || {
                let mut buffer = [std::mem::MaybeUninit::uninit(); 512];
                let mut reader = inotify::Reader::new(&reading, &mut buffer);
                while let Ok(event) = reader.next() {
                    if event.events().contains(ReadFlags::IGNORED) {
                        return;
                    }
                    if event
                        .events()
                        .intersects(ReadFlags::DELETE_SELF | ReadFlags::MOVE_SELF)
                    {
                        let _ = bus.post(gst::message::Application::new(
                            gst::Structure::new_empty(REMOVED),
                        ));
                        return;
                    }
                }
            })
            .ok()?;
        Some(Self { inotify, watch })
    }
}

impl Drop for FileWatch {
    fn drop(&mut self) {
        let _ = inotify::remove_watch(&self.inotify, self.watch);
    }
}
