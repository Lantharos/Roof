use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{DirBuilderExt, FileExt as UnixFileExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use gio::prelude::*;
use i18n::t;
use tempfile::TempDir;
use zbus::fdo;

const MAX_FILES: usize = 32;
const MAX_BYTES: u64 = 2 << 30;
const KEPT: Duration = Duration::from_secs(86400);

pub(super) type Offered = Vec<(String, zbus::OwnedFd)>;

pub(super) struct Batch {
    folders: Vec<TempDir>,
    pub paths: Vec<PathBuf>,
    pub apps: Vec<String>,
}

fn failed(e: io::Error) -> fdo::Error {
    fdo::Error::Failed(e.to_string())
}
fn cache() -> PathBuf {
    glib::user_cache_dir().join("roof/sent")
}

pub(super) fn sweep() {
    let Ok(entries) = fs::read_dir(cache()) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().as_encoded_bytes().starts_with(b"out-")
            && let Ok(changed) = entry.metadata().and_then(|info| info.modified())
            && changed.elapsed().is_ok_and(|age| age >= KEPT)
        {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn size(file: &File) -> fdo::Result<u64> {
    let metadata = file.metadata().map_err(failed)?;
    if !metadata.is_file() {
        return Err(fdo::Error::InvalidArgs(t!(crate::L10N, "send-file-type")));
    }
    Ok(metadata.len())
}

fn count(n: usize) -> fdo::Result<()> {
    if (1..=MAX_FILES).contains(&n) {
        Ok(())
    } else {
        Err(fdo::Error::InvalidArgs(t!(crate::L10N, "send-file-count")))
    }
}

fn copy(file: File, length: u64, target: &Path) -> io::Result<()> {
    let mut out = BufWriter::new(File::create_new(target)?);
    let mut bytes = vec![0; 1024 * 1024];
    let mut offset = 0;
    while offset < length {
        let n = bytes.len().min((length - offset) as usize);
        file.read_exact_at(&mut bytes[..n], offset)?;
        out.write_all(&bytes[..n])?;
        offset += n as u64;
    }
    out.flush()
}

impl Batch {
    pub fn receive(files: Offered, source: &str) -> fdo::Result<Self> {
        count(files.len())?;
        let mut checked = Vec::with_capacity(files.len());
        let mut left = MAX_BYTES;
        for (name, fd) in files {
            if name.len() > 255
                || name.is_empty()
                || matches!(name.as_str(), "." | "..")
                || name.contains('/')
            {
                return Err(fdo::Error::InvalidArgs(t!(crate::L10N, "send-file-name")));
            }
            let file = File::from(OwnedFd::from(fd));
            let length = size(&file)?;
            left = left
                .checked_sub(length)
                .ok_or_else(|| fdo::Error::InvalidArgs(t!(crate::L10N, "send-file-size")))?;
            checked.push((name, file, length));
        }
        sweep();
        let cache = cache();
        fs::DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(&cache)
            .map_err(failed)?;
        let mut paths = Vec::new();
        let mut folders = Vec::new();
        for (name, file, length) in checked {
            let folder = tempfile::Builder::new()
                .prefix("out-")
                .tempdir_in(&cache)
                .map_err(failed)?;
            let path = folder.path().join(name);
            copy(file, length, &path).map_err(failed)?;
            paths.push(path);
            folders.push(folder);
        }
        let apps = receivers(&paths, source);
        Ok(Self {
            folders,
            paths,
            apps,
        })
    }

    pub fn dropped(uris: Vec<String>) -> fdo::Result<Self> {
        count(uris.len())?;
        let mut paths = Vec::new();
        for uri in uris {
            let path = gio::File::for_uri(&uri)
                .path()
                .filter(|path| path.is_file())
                .ok_or_else(|| fdo::Error::InvalidArgs(t!(crate::L10N, "send-file-type")))?;
            paths.push(path);
        }
        let apps = receivers(&paths, "");
        Ok(Self {
            folders: Vec::new(),
            paths,
            apps,
        })
    }

    pub fn keep(self) {
        for folder in self.folders {
            let _ = folder.keep();
        }
    }
}

fn receivers(paths: &[PathBuf], source: &str) -> Vec<String> {
    let types = paths
        .iter()
        .filter_map(|path| {
            gio::File::for_path(path)
                .query_info(
                    "standard::content-type",
                    gio::FileQueryInfoFlags::NONE,
                    gio::Cancellable::NONE,
                )
                .ok()?
                .content_type()
        })
        .collect::<BTreeSet<_>>();
    let mut common = None::<BTreeSet<String>>;
    for mime in types {
        let handlers = gio::AppInfo::recommended_for_type(&mime)
            .into_iter()
            .filter(|app| app.should_show() && (app.supports_files() || app.supports_uris()))
            .filter_map(|app| app.id().map(|id| id.to_string()))
            .filter(|id| id.trim_end_matches(".desktop") != source);
        common = Some(match common {
            Some(known) => handlers.filter(|id| known.contains(id)).collect(),
            None => handlers.collect(),
        });
    }
    common.unwrap_or_default().into_iter().collect()
}
