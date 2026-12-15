use std::env;
use std::fs;
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use rustix::process::{Pid, PidfdFlags, pidfd_open};
use sha1::{Digest, Sha1};

struct Extraction {
    uri: String,
    child: Child,
    exited: OwnedFd,
}

pub(crate) struct Stills {
    folder: PathBuf,
    program: PathBuf,
    running: Vec<Extraction>,
}

fn data_dir() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(&env::var_os("HOME").unwrap_or_default()).join(".local/share")
        })
}

impl Stills {
    pub(crate) fn new(program: PathBuf) -> Self {
        Self {
            folder: data_dir().join("kestrel/wallpapers"),
            program,
            running: Vec::new(),
        }
    }

    fn path_of(&self, uri: &str) -> PathBuf {
        let digest = Sha1::digest(uri.as_bytes());
        let name: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        self.folder.join(format!("{name}.jpg"))
    }

    pub(crate) fn uri_of(&self, uri: &str) -> String {
        format!("file://{}", self.path_of(uri).display())
    }

    pub(crate) fn ready(&mut self, uri: &str) -> io::Result<bool> {
        let path = self.path_of(uri);
        if path.exists() {
            return Ok(true);
        }
        if !self.running.iter().any(|running| running.uri == uri) {
            fs::create_dir_all(&self.folder)?;
            let child = Command::new(&self.program)
                .arg("--still")
                .arg(uri)
                .arg(&path)
                .spawn()?;
            let exited = pidfd_open(Pid::from_child(&child), PidfdFlags::empty())?;
            self.running.push(Extraction {
                uri: uri.to_owned(),
                child,
                exited,
            });
        }
        Ok(false)
    }

    pub(crate) fn fds(&self) -> impl Iterator<Item = BorrowedFd<'_>> {
        self.running.iter().map(|running| running.exited.as_fd())
    }

    pub(crate) fn reap(&mut self) -> Vec<String> {
        let mut extracted = Vec::new();
        self.running.retain_mut(|running| {
            match running.child.try_wait() {
                Ok(Some(status)) => {
                    if status.success() {
                        extracted.push(running.uri.clone());
                    } else {
                        eprintln!("roof-wallpaper: no still frame from {}", running.uri);
                    }
                    false
                }
                _ => true,
            }
        });
        extracted
    }

    pub(crate) fn keep(&self, uris: &[String]) {
        let kept: Vec<PathBuf> = uris.iter().map(|uri| self.path_of(uri)).collect();
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        for entry in entries.flatten() {
            if !kept.contains(&entry.path()) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}
