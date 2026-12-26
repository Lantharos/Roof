use std::env;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use pictures::kept;

const FOLDER: &str = "roof-pictures";
const MAX_CACHED: usize = 64;

pub(crate) fn store_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<PathBuf> {
    let path = stored(&(width, height, rgba))?;
    if refresh(&path).is_ok() {
        return Some(path);
    }
    kept::write_rgba(&path, (width, height), rgba).ok()?;
    kept::prune(path.parent()?, MAX_CACHED);
    Some(path)
}

pub(crate) fn store_png(bytes: &[u8]) -> Option<PathBuf> {
    let path = stored(&bytes)?;
    if refresh(&path).is_err() {
        keep(&path, bytes).ok()?;
    }
    Some(path)
}

/// Writes a picture that takes the place of the oldest in a full folder.
pub(crate) fn keep(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let folder = path.parent().expect("a picture in a folder");
    fs::create_dir_all(folder)?;
    kept::write(path, bytes)?;
    kept::prune(folder, MAX_CACHED);
    Ok(())
}

/// Makes a picture the newest in its folder.
pub(crate) fn refresh(path: &Path) -> io::Result<()> {
    File::open(path)?.set_modified(SystemTime::now())
}

/// The file name of the picture that belongs to a key.
pub(crate) fn name(key: &impl Hash) -> String {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    format!("{:016x}.png", hasher.finish())
}

fn stored(key: &impl Hash) -> Option<PathBuf> {
    let folder = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join(FOLDER);
    fs::create_dir_all(&folder).ok()?;
    Some(folder.join(name(key)))
}
