//! Files made from pictures and kept in a folder of their own, which are
//! only ever seen whole and give way to newer ones.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn replace<E: From<io::Error>>(
    path: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> Result<(), E>,
) -> Result<(), E> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let partial = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let written = (|| {
        let mut file = BufWriter::new(File::create(&partial)?);
        write(&mut file)?;
        file.flush()?;
        Ok(fs::rename(&partial, path)?)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&partial);
    }
    written
}

pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    replace(path, |file| file.write_all(bytes))
}

pub fn write_rgba(path: &Path, size: (u32, u32), rgba: &[u8]) -> Result<(), png::EncodingError> {
    replace(path, |file| {
        let mut encoder = png::Encoder::new(file, size.0, size.1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(rgba)?;
        writer.finish()
    })
}

/// Removes the oldest files until `most` are left.
pub fn prune(folder: &Path, most: usize) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut files: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .collect();
    let extra = files.len().saturating_sub(most);
    if extra == 0 {
        return;
    }
    files.sort_unstable();
    for (_, path) in &files[..extra] {
        let _ = fs::remove_file(path);
    }
}
