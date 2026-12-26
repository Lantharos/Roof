mod flutes;
mod frost;
mod glass;
mod tint;

use std::cell::OnceCell;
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

use feeds::outbox::{self, Inbox, Outbox};
use tones::color::{Tonal, to_hex};
use tones::palette::scheme;
use tones::seeds::{NEUTRAL, accent_color, wallpaper_seeds};

const FOLDER: &str = "roof-monument";
const SVG_SIZE: u32 = 2048;

#[derive(Clone, PartialEq)]
struct Wanted {
    picture: Option<PathBuf>,
    focus: [f32; 2],
    clock: tint::ClockLook,
    size: (u32, u32),
}

pub(crate) struct Backdrop {
    inbox: Inbox,
    wanted: Sender<Wanted>,
}

impl Backdrop {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        Self::painting(false)
    }

    /// Also takes the accent and palettes from the wallpaper shown, under
    /// `appearance`, for the login screen, where no desktop part does.
    pub(crate) fn tinting() -> Result<Self, adler::Error> {
        Self::painting(true)
    }

    fn painting(tinting: bool) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (wanted, received) = mpsc::channel();
        thread::Builder::new()
            .name("monument-backdrop".into())
            .spawn(move || paint(&received, &outbox, tinting))?;
        Ok(Self { inbox, wanted })
    }
}

/// A wallpaper, opened only when something needs its pixels.
struct Picture<'a> {
    path: &'a Path,
    image: OnceCell<Option<Image>>,
}

impl<'a> Picture<'a> {
    fn new(path: &'a Path) -> Self {
        Self {
            path,
            image: OnceCell::new(),
        }
    }

    /// Which picture is at the path, as system files all share one time.
    fn version(&self) -> Option<(SystemTime, u64)> {
        let meta = fs::metadata(self.path).ok()?;
        Some((meta.modified().ok()?, meta.len()))
    }

    fn image(&self) -> Option<&Image> {
        self.image
            .get_or_init(|| {
                pictures::open(self.path, SVG_SIZE)
                    .inspect_err(|error| {
                        eprintln!("monument: couldn't open {}: {error}", self.path.display())
                    })
                    .ok()
            })
            .as_ref()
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
            focus: [0, 1].map(|axis| {
                request["focus"][axis]
                    .as_f64()
                    .unwrap_or(0.5)
                    .clamp(0.0, 1.0) as f32
            }),
            clock: tint::ClockLook {
                chosen: request["clockColor"].as_str().unwrap_or_default().into(),
                place: request["clockPlace"]
                    .as_str()
                    .unwrap_or("top-center")
                    .into(),
                dark: request["dark"].as_bool().unwrap_or(true),
                material: request["material"].as_str().unwrap_or_default().into(),
            },
            size: (length("width"), length("height")),
        });
        false
    }
}

fn paint(received: &Receiver<Wanted>, outbox: &Outbox, tinting: bool) {
    let mut shown: Option<Wanted> = None;
    while let Ok(mut wanted) = received.recv() {
        while let Ok(newer) = received.try_recv() {
            wanted = newer;
        }
        if shown.as_ref() == Some(&wanted) || wanted.size.0 == 0 || wanted.size.1 == 0 {
            continue;
        }
        let picture = wanted.picture.as_deref().map(Picture::new);
        let repainted = shown.as_ref().map(|shown| &shown.picture) != Some(&wanted.picture);
        if tinting && repainted {
            let seed = picture.as_ref().and_then(seed_of).unwrap_or(NEUTRAL);
            outbox.send("appearance", appearance(seed).to_string());
        }
        let painted = picture
            .as_ref()
            .and_then(|picture| frosted(picture, &wanted));
        outbox.send(
            "backdrop",
            json!({ "picture": painted.as_ref().map(|(path, _)| path), "clock": painted.map(|(_, clock)| clock).unwrap_or_else(|| tint::clock_color(&wanted.clock, &[])) })
                .to_string(),
        );
        shown = Some(wanted);
    }
}

fn frosted(picture: &Picture, wanted: &Wanted) -> Option<(PathBuf, String)> {
    let stored = stored(&(
        picture.path,
        picture.version(),
        wanted.size,
        wanted.focus.map(f32::to_bits),
        &wanted.clock.material,
        wanted.clock.dark,
    ))?;
    let grid = stored.with_extension("samples");
    if stored.exists()
        && let Ok(bytes) = fs::read(&grid)
        && bytes.len() == (tones::GRID * tones::GRID * 3) as usize
    {
        return Some((
            stored,
            tint::clock_color(&wanted.clock, bytes.as_chunks::<3>().0),
        ));
    }
    let image = picture.image()?;
    let glass = glass::glass_for(&wanted.clock.material, wanted.clock.dark);
    let pixels = frost::covering(image, wanted.size, glass.shrink, wanted.focus);
    let samples = pixels.samples();
    let color = tint::clock_color(&wanted.clock, &samples);
    let (width, height, rgba) = frost::frosted(pixels, &glass, wanted.clock.dark);
    write_png(&stored, width, height, &rgba)?;
    write_atomic(&grid, samples.as_flattened())?;
    if let Some(folder) = stored.parent() {
        prune_cache(folder, 24);
    }
    Some((stored, color))
}

fn stored(key: &impl Hash) -> Option<PathBuf> {
    let folder = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".cache")))?
        .join(FOLDER);
    fs::create_dir_all(&folder).ok()?;
    let mut hasher = DefaultHasher::new();
    env!("BACKDROP_CODE").hash(&mut hasher);
    key.hash(&mut hasher);
    Some(folder.join(format!("{:016x}.png", hasher.finish())))
}

/// The colour the desktop would take its accent from, kept beside the
/// frosted pictures so a wallpaper is sampled once.
fn seed_of(picture: &Picture) -> Option<Tonal> {
    let kept = stored(&(picture.path, picture.version()))?.with_extension("seed");
    let read = fs::read_to_string(&kept).ok().and_then(|text| {
        let (hue, chroma) = text.split_once(' ')?;
        Some(Tonal {
            hue: hue.parse().ok()?,
            chroma: chroma.parse().ok()?,
        })
    });
    if read.is_some() {
        return read;
    }
    let image = picture.image()?;
    let samples = tones::samples(image.width, image.height, &image.pixels);
    let seed = wallpaper_seeds(&samples)
        .first()
        .copied()
        .unwrap_or(NEUTRAL);
    let _ = write_atomic(&kept, format!("{} {}", seed.hue, seed.chroma).as_bytes());
    Some(seed)
}

fn appearance(seed: Tonal) -> Value {
    json!({
        "accent": to_hex(accent_color(seed)),
        "light": scheme(seed, false, false).colors,
        "dark": scheme(seed, true, false).colors,
    })
}

fn temp_path(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Option<()> {
    let temp = temp_path(path);
    if fs::write(&temp, bytes).is_err() || fs::rename(&temp, path).is_err() {
        let _ = fs::remove_file(&temp);
        return None;
    }
    Some(())
}

fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Option<()> {
    let temp = temp_path(path);
    let written = (|| -> Option<()> {
        let file = fs::File::create(&temp).ok()?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().ok()?.write_image_data(rgba).ok()?;
        fs::rename(&temp, path).ok()
    })();
    if written.is_none() {
        let _ = fs::remove_file(&temp);
    }
    written
}

fn prune_cache(folder: &Path, keep: usize) {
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
    if files.len() <= keep {
        return;
    }
    files.sort_by_key(|(modified, _)| *modified);
    for (_, path) in files.iter().take(files.len() - keep) {
        let _ = fs::remove_file(path);
    }
}
