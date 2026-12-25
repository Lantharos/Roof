use std::env;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const FOLDER: &str = "roof-pictures";
const MAX_CACHED: usize = 64;

pub(crate) fn store_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<PathBuf> {
    let path = stored(&(width, height, rgba))?;
    if refresh(&path).is_ok() {
        return Some(path);
    }
    let temp = temp_path(&path);
    let written = (|| -> Option<()> {
        let file = File::create(&temp).ok()?;
        let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().ok()?.write_image_data(rgba).ok()?;
        fs::rename(&temp, &path).ok()
    })();
    if written.is_none() {
        let _ = fs::remove_file(&temp);
        return None;
    }
    if let Some(folder) = path.parent() {
        prune(folder);
    }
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
    let temp = temp_path(path);
    if let Err(error) = fs::write(&temp, bytes).and_then(|()| fs::rename(&temp, path)) {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    prune(folder);
    Ok(())
}

fn temp_path(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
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

fn prune(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut files: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let modified = entry.metadata().ok()?.modified().ok()?;
            Some((modified, path))
        })
        .collect();
    if files.len() <= MAX_CACHED {
        return;
    }
    files.sort_by_key(|(modified, _)| *modified);
    for (_, path) in files.iter().take(files.len() - MAX_CACHED) {
        let _ = fs::remove_file(path);
    }
}
