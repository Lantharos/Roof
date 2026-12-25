use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, ErrorKind};
use std::path::{Path, PathBuf};

use i18n::t;
use image::RgbaImage;
use settings::Snapshot;
use status::folders;

use crate::L10N;

const LOCKDOWN: &str = "/org/gnome/desktop/lockdown/disable-save-to-disk";
const MARK: &str = "user.luft.screenshots";

pub(crate) fn open(path: &Path) -> io::Result<RgbaImage> {
    let picture = image::open(path).map_err(io::Error::other)?;
    Ok(picture.into_rgba8())
}

pub(crate) fn cropped(picture: &RgbaImage, [x, y, width, height]: [u32; 4]) -> RgbaImage {
    let x = x.min(picture.width() - 1);
    let y = y.min(picture.height() - 1);
    let width = width.clamp(1, picture.width() - x);
    let height = height.clamp(1, picture.height() - y);
    let stride = picture.width() as usize * 4;
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for row in picture
        .chunks_exact(stride)
        .skip(y as usize)
        .take(height as usize)
    {
        rgba.extend_from_slice(&row[x as usize * 4..][..width as usize * 4]);
    }
    RgbaImage::from_raw(width, height, rgba).expect("every row was copied")
}

fn write(picture: &RgbaImage, file: File) -> io::Result<()> {
    let mut encoder = png::Encoder::new(BufWriter::new(file), picture.width(), picture.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(picture))
        .map_err(io::Error::other)
}

fn screenshots_folder() -> io::Result<PathBuf> {
    let folder = folders::special("PICTURES").join(t!(L10N, "screenshot-screenshots-folder"));
    fs::create_dir_all(&folder)?;
    let _ = rustix::fs::setxattr(&folder, MARK, b"1", rustix::fs::XattrFlags::empty());
    Ok(folder)
}

fn free_file(folder: &Path) -> io::Result<(PathBuf, File)> {
    let now = folders::now();
    let timestamp = format!("{} {}", now.date, now.time);
    let name = t!(L10N, "screenshot-file", timestamp = timestamp);
    for index in 0.. {
        let suffix = if index == 0 {
            String::new()
        } else {
            format!("-{index}")
        };
        let path = folder.join(format!("{name}{suffix}.png"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    unreachable!("some numbered name is free")
}

pub(crate) struct Saved {
    pub(crate) file: Option<PathBuf>,
    pub(crate) clip: PathBuf,
}

/// Saves a picture that hasn't changed since it was taken.
pub(crate) fn keep(taken: &Path, scratch: &Path) -> io::Result<Saved> {
    let mut taken = File::open(taken)?;
    store(scratch, |mut file| {
        io::copy(&mut taken, &mut file).map(drop)
    })
}

pub(crate) fn save(picture: &RgbaImage, scratch: &Path) -> io::Result<Saved> {
    store(scratch, |file| write(picture, file))
}

fn store(scratch: &Path, fill: impl FnOnce(File) -> io::Result<()>) -> io::Result<Saved> {
    if Snapshot::current().flag(LOCKDOWN, false) {
        fs::create_dir_all(scratch)?;
        let clip = scratch.join("copied.png");
        fill(File::create(&clip)?)?;
        return Ok(Saved { file: None, clip });
    }
    let (path, file) = free_file(&screenshots_folder()?)?;
    fill(file)?;
    Ok(Saved {
        file: Some(path.clone()),
        clip: path,
    })
}
