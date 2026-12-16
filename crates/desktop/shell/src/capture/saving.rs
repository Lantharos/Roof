use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, ErrorKind};
use std::path::{Path, PathBuf};

use i18n::t;
use settings::Snapshot;
use status::folders;

use crate::L10N;

const LOCKDOWN: &str = "/org/gnome/desktop/lockdown/disable-save-to-disk";
const MARK: &str = "user.luft.screenshots";

pub(crate) struct Picture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Picture {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let mut decoder = png::Decoder::new(io::BufReader::new(File::open(path)?));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().map_err(io::Error::other)?;
        let mut rgba = vec![0; reader.output_buffer_size().unwrap_or_default()];
        let frame = reader.next_frame(&mut rgba).map_err(io::Error::other)?;
        rgba.truncate(frame.buffer_size());
        Ok(Self {
            width: frame.width,
            height: frame.height,
            rgba,
        })
    }

    pub(crate) fn width(&self) -> u32 {
        self.width
    }

    pub(crate) fn into_parts(self) -> (u32, u32, Vec<u8>) {
        (self.width, self.height, self.rgba)
    }

    pub(crate) fn from_parts(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self {
            width,
            height,
            rgba,
        }
    }

    pub(crate) fn cropped(self, [x, y, width, height]: [u32; 4]) -> Self {
        let x = x.min(self.width.saturating_sub(1));
        let y = y.min(self.height.saturating_sub(1));
        let width = width.clamp(1, self.width - x);
        let height = height.clamp(1, self.height - y);
        let stride = self.width as usize * 4;
        let rgba = (y..y + height)
            .flat_map(|row| {
                let start = row as usize * stride + x as usize * 4;
                self.rgba[start..start + width as usize * 4].iter().copied()
            })
            .collect();
        Self {
            width,
            height,
            rgba,
        }
    }

    fn write(&self, file: File) -> io::Result<()> {
        let mut encoder = png::Encoder::new(BufWriter::new(file), self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&self.rgba))
            .map_err(io::Error::other)
    }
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

pub(crate) fn save(picture: &Picture, scratch: &Path) -> io::Result<Saved> {
    if Snapshot::current().flag(LOCKDOWN, false) {
        fs::create_dir_all(scratch)?;
        let clip = scratch.join("copied.png");
        picture.write(File::create(&clip)?)?;
        return Ok(Saved { file: None, clip });
    }
    let (path, file) = free_file(&screenshots_folder()?)?;
    picture.write(file)?;
    Ok(Saved {
        file: Some(path.clone()),
        clip: path,
    })
}
