use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use rustix::fs::inotify::{self, CreateFlags, Reader, WatchFlags};

pub struct FileWatches {
    inotify: OwnedFd,
    watched: HashMap<i32, Vec<(u64, Vec<u8>)>>,
}

impl FileWatches {
    pub fn new() -> rustix::io::Result<Self> {
        Ok(Self {
            inotify: inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?,
            watched: HashMap::new(),
        })
    }

    pub fn fd(&self) -> BorrowedFd<'_> {
        self.inotify.as_fd()
    }

    pub fn watch(&mut self, id: u64, path: &Path) -> Result<(), String> {
        let (folder, name) = if path.is_dir() {
            (path, OsStr::new(""))
        } else {
            let folder = path.parent().ok_or("a file needs a folder")?;
            let name = path.file_name().ok_or("a file needs a name")?;
            let _ = fs::create_dir_all(folder);
            (folder, name)
        };
        let descriptor = inotify::add_watch(
            &self.inotify,
            folder,
            WatchFlags::CLOSE_WRITE
                | WatchFlags::MOVED_TO
                | WatchFlags::MOVED_FROM
                | WatchFlags::CREATE
                | WatchFlags::DELETE,
        )
        .map_err(|error| error.to_string())?;
        self.watched
            .entry(descriptor)
            .or_default()
            .push((id, name.as_bytes().to_vec()));
        Ok(())
    }

    pub fn unwatch(&mut self, id: u64) {
        self.watched.retain(|&wd, watchers| {
            watchers.retain(|&(watcher, _)| watcher != id);
            if watchers.is_empty() {
                let _ = inotify::remove_watch(&self.inotify, wd);
                false
            } else {
                true
            }
        });
    }

    pub fn changed(&mut self) -> Vec<u64> {
        let mut buffer = [std::mem::MaybeUninit::uninit(); 4096];
        let mut reader = Reader::new(&self.inotify, &mut buffer);
        let mut changed = Vec::new();
        while let Ok(event) = reader.next() {
            let Some(watchers) = self.watched.get(&event.wd()) else {
                continue;
            };
            let name = event
                .file_name()
                .map(|name| OsStr::from_bytes(name.to_bytes()));
            for (id, wanted) in watchers {
                if (wanted.is_empty()
                    || name.is_some_and(|name| name.as_bytes() == wanted.as_slice()))
                    && !changed.contains(id)
                {
                    changed.push(*id);
                }
            }
        }
        changed
    }
}
