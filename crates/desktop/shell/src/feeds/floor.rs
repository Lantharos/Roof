mod previews;
mod transfer;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::thread;

use adler::{Feed, Image, Update};
use feeds::Notifier;
use rustix::event::{PollFd, PollFlags, poll};
use settings::Watcher;

const GRID: u32 = 48;
const SVG_SIZE: u32 = 512;

pub(crate) struct Floor {
    previews: previews::Previews,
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
        let previews = previews::Previews::start(notifier.clone())?;
        Ok(Self {
            notifier,
            woken,
            previews,
        })
    }
}

impl Feed for Floor {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        match topic {
            "desktop-transfer" => transfer::start(json, self.notifier.clone()),
            "wallpaper-previews" => self.previews.request(json),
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
            notifier.publish("floor", samples(wanted.as_deref()));
            shown = Some(wanted);
        }
        poll(&mut [PollFd::new(&watcher.fd(), PollFlags::IN)], None)?;
        watcher.drain();
    }
}

fn samples(path: Option<&Path>) -> String {
    let Some(image) = path.and_then(|path| Image::open(path, SVG_SIZE).ok()) else {
        return "[]".into();
    };
    let (width, height) = (image.width as usize, image.height as usize);
    let cells = GRID as usize;
    let mut channels = Vec::with_capacity(cells * cells * 3);
    for row in 0..cells {
        let y = (2 * row + 1) * height / (2 * cells);
        for column in 0..cells {
            let x = (2 * column + 1) * width / (2 * cells);
            let at = (y * width + x) * 4;
            channels.extend_from_slice(&image.pixels[at..at + 3]);
        }
    }
    serde_json::to_string(&channels).expect("numbers serialize")
}
