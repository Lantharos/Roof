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

use adler::{Feed, Image, Update};
use serde_json::{Value, json};

use roof_status::outbox::{self, Inbox, Outbox};

use tint::{ClockLook, Sample};

const FOLDER: &str = "roof-lock";
const SVG_SIZE: u32 = 2048;
const SAMPLE_GRID: usize = 48;

#[derive(Clone, Hash, PartialEq)]
struct Frost {
    picture: Option<PathBuf>,
    dark: bool,
    material: String,
    size: (u32, u32),
}

struct Wanted {
    frost: Frost,
    clock: ClockLook,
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
        let text = |key: &str| String::from(request[key].as_str().unwrap_or_default());
        let dark = request["dark"].as_bool().unwrap_or(true);
        let _ = self.wanted.send(Wanted {
            frost: Frost {
                picture: request["picture"].as_str().map(PathBuf::from),
                dark,
                material: text("material"),
                size: (length("width"), length("height")),
            },
            clock: ClockLook {
                chosen: text("clockColor"),
                material: text("material"),
                place: text("clockPlace"),
                dark,
            },
        });
        false
    }
}

type Painted = Option<(PathBuf, Vec<Sample>)>;

fn paint(received: &Receiver<Wanted>, outbox: &Outbox) {
    let mut frosted_for = None;
    let mut painted: Painted = None;
    let mut sent = None;
    let mut send = |painted: &Painted, clock: &ClockLook| {
        let samples = painted.as_ref().map_or(&[][..], |(_, samples)| samples);
        let shown = (
            painted.as_ref().map(|(path, _)| path.clone()),
            tint::clock_color(clock, samples),
        );
        if sent.as_ref() != Some(&shown) {
            outbox.send(
                "backdrop",
                json!({ "picture": shown.0, "clock": shown.1 }).to_string(),
            );
            sent = Some(shown);
        }
    };
    while let Ok(mut wanted) = received.recv() {
        while let Ok(newer) = received.try_recv() {
            wanted = newer;
        }
        if wanted.frost.size.0 == 0 || wanted.frost.size.1 == 0 {
            continue;
        }
        if frosted_for.as_ref() != Some(&wanted.frost) {
            let picture = wanted.frost.picture.as_deref();
            let stored = picture.and_then(|picture| stored(picture, &wanted.frost));
            painted = stored.as_deref().and_then(cached);
            if painted.is_none() {
                if frosted_for.is_none() {
                    send(&None, &wanted.clock);
                }
                painted = picture
                    .zip(stored)
                    .and_then(|(picture, stored)| frosted(picture, stored, &wanted.frost));
            }
            frosted_for = Some(wanted.frost);
        }
        send(&painted, &wanted.clock);
    }
}

fn cached(stored: &Path) -> Painted {
    let bytes = fs::read(stored.with_extension("samples")).ok()?;
    stored
        .exists()
        .then(|| (stored.to_owned(), bytes.as_chunks::<3>().0.to_vec()))
}

fn frosted(picture: &Path, stored: PathBuf, wanted: &Frost) -> Painted {
    let image = Image::open(picture, SVG_SIZE)
        .inspect_err(|error| eprintln!("roof-lock: couldn't open {}: {error}", picture.display()))
        .ok()?;
    let samples = samples_of(&image);
    let glass = glass::glass_for(&wanted.material, wanted.dark);
    let pixels = frost::covering(&image, wanted.size, glass.shrink);
    let (width, height, rgba) = frost::frosted(pixels, &glass, wanted.dark);
    write_png(&stored, width, height, &rgba)?;
    fs::write(stored.with_extension("samples"), samples.as_flattened()).ok()?;
    Some((stored, samples))
}

fn samples_of(image: &Image) -> Vec<Sample> {
    let (width, height) = (image.width as usize, image.height as usize);
    let mut samples = Vec::with_capacity(SAMPLE_GRID * SAMPLE_GRID);
    for row in 0..SAMPLE_GRID {
        let y = (row * 2 + 1) * height / (SAMPLE_GRID * 2);
        for column in 0..SAMPLE_GRID {
            let x = (column * 2 + 1) * width / (SAMPLE_GRID * 2);
            let pixel = &image.pixels[(y * width + x) * 4..][..3];
            samples.push([pixel[0], pixel[1], pixel[2]]);
        }
    }
    samples
}

fn stored(picture: &Path, wanted: &Frost) -> Option<PathBuf> {
    let modified = fs::metadata(picture).and_then(|meta| meta.modified()).ok();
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
