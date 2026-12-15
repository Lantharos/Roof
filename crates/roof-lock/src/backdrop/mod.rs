mod flutes;
mod frost;
mod glass;
mod tint;

use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::fd::BorrowedFd;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::SystemTime;

use adler::{Feed, Image, Update};
use serde_json::{Value, json};

use roof_status::outbox::{self, Inbox, Outbox};

const FOLDER: &str = "roof-lock";
const SVG_SIZE: u32 = 2048;
const MOST_SAMPLES: usize = 4096;

#[derive(Clone, Hash, PartialEq)]
struct Wanted {
    picture: Option<PathBuf>,
    dark: bool,
    material: String,
    size: (u32, u32),
}

pub(crate) struct Backdrop {
    inbox: Inbox,
    wanted: Sender<Wanted>,
}

impl Backdrop {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (wanted, received) = mpsc::channel();
        thread::Builder::new()
            .name("roof-lock-backdrop".into())
            .spawn(move || paint(&received, &outbox))?;
        Ok(Self { inbox, wanted })
    }
}

impl Feed for Backdrop {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "backdrop" {
            return false;
        }
        let Ok(request) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let length = |key: &str| request[key].as_u64().unwrap_or_default() as u32;
        let _ = self.wanted.send(Wanted {
            picture: request["picture"].as_str().map(PathBuf::from),
            dark: request["dark"].as_bool().unwrap_or(true),
            material: request["material"].as_str().unwrap_or_default().into(),
            size: (length("width"), length("height")),
        });
        false
    }
}

fn paint(received: &Receiver<Wanted>, outbox: &Outbox) {
    let mut shown = None;
    while let Ok(mut wanted) = received.recv() {
        while let Ok(newer) = received.try_recv() {
            wanted = newer;
        }
        if shown.as_ref() == Some(&wanted) || wanted.size.0 == 0 || wanted.size.1 == 0 {
            continue;
        }
        let painted = wanted
            .picture
            .as_deref()
            .and_then(|picture| frosted(picture, &wanted));
        outbox.send(
            "backdrop",
            json!({ "picture": painted.as_ref().map(|(path, _)| path), "clock": painted.map(|(_, clock)| clock) })
                .to_string(),
        );
        shown = Some(wanted);
    }
}

fn frosted(picture: &Path, wanted: &Wanted) -> Option<(PathBuf, String)> {
    let modified = fs::metadata(picture).and_then(|meta| meta.modified()).ok();
    let stored = stored(wanted, modified)?;
    let clock = stored.with_extension("clock");
    if let (true, Ok(color)) = (stored.exists(), fs::read_to_string(&clock)) {
        return Some((stored, color));
    }
    let image = Image::open(picture, SVG_SIZE)
        .inspect_err(|error| eprintln!("roof-lock: couldn't open {}: {error}", picture.display()))
        .ok()?;
    let glass = glass::glass_for(&wanted.material, wanted.dark);
    let pixels = frost::covering(&image, wanted.size, glass.shrink);
    let stride = (pixels.rgb.len() / MOST_SAMPLES).max(1);
    let samples: Vec<[f32; 3]> = pixels.rgb.iter().step_by(stride).copied().collect();
    let color = tint::clock_color(&samples, wanted.dark);
    let (width, height, rgba) = frost::frosted(pixels, &glass, wanted.dark);
    write_png(&stored, width, height, &rgba)?;
    fs::write(&clock, &color).ok()?;
    Some((stored, color))
}

fn stored(wanted: &Wanted, modified: Option<SystemTime>) -> Option<PathBuf> {
    let folder = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join(FOLDER);
    fs::create_dir_all(&folder).ok()?;
    let mut hasher = DefaultHasher::new();
    (wanted, modified).hash(&mut hasher);
    Some(folder.join(format!("{:016x}.png", hasher.finish())))
}

fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Option<()> {
    let file = fs::File::create(path).ok()?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().ok()?.write_image_data(rgba).ok()
}
