mod context;
mod transfer;

use std::io::Cursor;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::thread;
use std::{fs, io};

use adler::{Feed, Image, Update};
use feeds::Notifier;
use image::{ImageBuffer, ImageFormat, Rgba, RgbaImage, imageops};
use rustix::event::{PollFd, PollFlags, poll};
use serde_json::json;
use settings::Watcher;

use super::picture;

const GRID: u32 = 48;
const SVG_SIZE: u32 = 512;

pub(crate) struct Floor {
    notifier: Notifier,
    woken: OwnedFd,
}

impl Floor {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let watcher = Watcher::new()?;
        let publisher = notifier.clone();
        thread::Builder::new()
            .name("roof-floor".into())
            .spawn(move || {
                if let Err(error) = follow(&watcher, &publisher) {
                    eprintln!("roof: wallpaper colours stopped: {error}");
                }
            })?;
        Ok(Self { notifier, woken })
    }
}

impl Feed for Floor {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        match topic {
            "desktop-context" => context::start(json, self.notifier.clone()),
            "desktop-transfer" => transfer::start(json, self.notifier.clone()),
            _ => false,
        }
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }
}

fn follow(watcher: &Watcher, notifier: &Notifier) -> rustix::io::Result<()> {
    let mut shown: Option<Option<PathBuf>> = None;
    loop {
        let wanted = watcher.settings().wallpaper;
        if shown.as_ref() != Some(&wanted) {
            let (kept, preview) = wanted.as_deref().and_then(preview).unzip();
            notifier.publish("floor", samples(preview.as_ref()));
            let picture = json!({ "source": wanted, "preview": kept });
            notifier.publish("workspace-picture", picture.to_string());
            shown = Some(wanted);
        }
        poll(&mut [PollFd::new(&watcher.fd(), PollFlags::IN)], None)?;
        watcher.drain();
    }
}

fn samples(preview: Option<&RgbaImage>) -> String {
    let Some(preview) = preview else {
        return "[]".into();
    };
    let at = |cell: u32, length: u32| (2 * cell + 1) * length / (2 * GRID);
    let channels: Vec<u8> = (0..GRID)
        .flat_map(|row| (0..GRID).map(move |column| (column, row)))
        .flat_map(|(column, row)| {
            let (x, y) = (at(column, preview.width()), at(row, preview.height()));
            let [red, green, blue, _] = preview.get_pixel(x, y).0;
            [red, green, blue]
        })
        .collect();
    serde_json::to_string(&channels).expect("numbers serialize")
}

/// A small copy of the wallpaper, which is kept until the wallpaper changes.
fn preview(wallpaper: &Path) -> Option<(PathBuf, RgbaImage)> {
    let file = fs::metadata(wallpaper).ok()?;
    let name = picture::name(&(wallpaper, file.modified().ok()?, file.len()));
    let kept = glib::user_cache_dir().join("roof/wallpaper").join(name);
    if let Ok(preview) = image::open(&kept) {
        let _ = picture::refresh(&kept);
        return Some((kept, preview.into_rgba8()));
    }
    let preview = thumbnail(&pictures::open(wallpaper, SVG_SIZE).ok()?)?;
    let mut png = Cursor::new(Vec::new());
    let written = preview
        .write_to(&mut png, ImageFormat::Png)
        .map_err(io::Error::other)
        .and_then(|()| picture::keep(&kept, png.get_ref()));
    if let Err(error) = written {
        eprintln!("roof: the wallpaper's preview can't be kept: {error}");
    }
    Some((kept, preview))
}

fn thumbnail(image: &Image) -> Option<RgbaImage> {
    let pixels = ImageBuffer::<Rgba<u8>, _>::from_raw(image.width, image.height, &*image.pixels)?;
    let scale = (image.height as f64 / 252.0)
        .max(image.width as f64 / 672.0)
        .max(1.0);
    let size = |n: u32| (n as f64 / scale).round().max(1.0) as u32;
    let mut preview = imageops::thumbnail(&pixels, size(image.width), size(image.height));
    for pixel in preview.pixels_mut() {
        let a = u16::from(pixel[3]);
        if a > 0 && a < 255 {
            for component in &mut pixel.0[..3] {
                *component = ((u16::from(*component) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Some(preview)
}
