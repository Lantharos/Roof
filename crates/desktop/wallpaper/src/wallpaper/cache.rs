use std::env;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use tones::GRID;
use tones::color::Rgb;

use crate::wallpaper::buffers::Frame;
use crate::wallpaper::pictures::Job;

const KEPT: usize = 3;
const SAMPLES: usize = (GRID * GRID) as usize;

/// Where a picture is kept scaled for these displays, so the next sign-in
/// shows it without opening it again.
pub(crate) fn place(job: &Job) -> Option<PathBuf> {
    let picture = fs::metadata(&job.path).ok()?;
    let mut key = DefaultHasher::new();
    (
        &job.path,
        picture.mtime(),
        picture.mtime_nsec(),
        picture.size(),
        job.style,
    )
        .hash(&mut key);
    for target in &job.targets {
        (target.physical, target.rect.map(f64::to_bits)).hash(&mut key);
    }
    let folder = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(&env::var_os("HOME")?).join(".cache")))?;
    Some(
        folder
            .join("roof/wallpaper")
            .join(format!("{:016x}", key.finish())),
    )
}

pub(crate) fn load(place: &Path) -> Option<(Frame, Vec<Rgb>)> {
    let mut file = File::open(place).ok()?;
    let mut size = [[0; 4]; 2];
    file.read_exact(size.as_flattened_mut()).ok()?;
    let mut samples = vec![[0; 3]; SAMPLES];
    file.read_exact(samples.as_flattened_mut()).ok()?;
    let [width, height] = size.map(u32::from_le_bytes);
    let frame = Frame::new((width, height), |memory| {
        io::copy(&mut file, memory).map(drop)
    });
    Some((frame.ok()?, samples))
}

pub(crate) fn keep(place: &Path, frame: &Frame, samples: &[Rgb]) -> io::Result<()> {
    let folder = place.parent().expect("kept in a folder");
    fs::create_dir_all(folder)?;
    let partial = place.with_extension("partial");
    let mut file = File::create(&partial)?;
    file.write_all(
        [frame.size.0, frame.size.1]
            .map(u32::to_le_bytes)
            .as_flattened(),
    )?;
    file.write_all(samples.as_flattened())?;
    frame.copy_to(&mut file)?;
    fs::rename(&partial, place)?;
    let mut kept: Vec<(SystemTime, PathBuf)> = fs::read_dir(folder)?
        .flatten()
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .collect();
    kept.sort_unstable();
    for (_, old) in kept.iter().rev().skip(KEPT) {
        fs::remove_file(old)?;
    }
    Ok(())
}
