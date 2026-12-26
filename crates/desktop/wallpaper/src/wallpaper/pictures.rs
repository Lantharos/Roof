use std::io::Write;
use std::path::{Path, PathBuf};

use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use image::{DynamicImage, RgbaImage};
use tones::color::Rgb;
use wallpaper::{Style, fit};

use crate::wallpaper::buffers::Frame;
use crate::wallpaper::{Error, cache};

const BYTES: usize = 4;

struct Pixels {
    size: (u32, u32),
    data: Vec<u8>,
}

impl From<DynamicImage> for Pixels {
    fn from(picture: DynamicImage) -> Self {
        let size = (picture.width(), picture.height());
        if !picture.color().has_alpha() {
            let rgb = picture.into_rgb8();
            let mut data = vec![u8::MAX; rgb.len() / 3 * BYTES];
            let pixels = data.as_chunks_mut::<BYTES>().0;
            for (pixel, &[red, green, blue]) in pixels.iter_mut().zip(rgb.as_chunks::<3>().0) {
                *pixel = [blue, green, red, u8::MAX];
            }
            return Self { size, data };
        }
        let mut data = picture.into_rgba8().into_raw();
        for pixel in data.as_chunks_mut::<BYTES>().0 {
            let alpha = u16::from(pixel[3]);
            let over_black = |channel: u8| ((u16::from(channel) * alpha + 127) / 255) as u8;
            *pixel = [
                over_black(pixel[2]),
                over_black(pixel[1]),
                over_black(pixel[0]),
                u8::MAX,
            ];
        }
        Self { size, data }
    }
}

impl Pixels {
    fn black(size: (u32, u32)) -> Self {
        let mut data = vec![0; size.0 as usize * size.1 as usize * BYTES];
        for pixel in data.as_chunks_mut::<BYTES>().0 {
            pixel[3] = u8::MAX;
        }
        Self { size, data }
    }

    fn samples(&self) -> Vec<Rgb> {
        let mut samples = tones::samples(self.size.0, self.size.1, &self.data);
        for pixel in &mut samples {
            pixel.swap(0, 2);
        }
        samples
    }

    fn frame(&self) -> Result<Frame, Error> {
        Ok(Frame::new(self.size, |memory| {
            memory.write_all(&self.data)
        })?)
    }

    fn blit(&mut self, picture: &Self, at: (i64, i64)) {
        let width = i64::from(self.size.0);
        let height = i64::from(self.size.1);
        let left = at.0.max(0);
        let right = (at.0 + i64::from(picture.size.0)).min(width);
        if left >= right {
            return;
        }
        let row = (right - left) as usize * BYTES;
        for y in at.1.max(0)..(at.1 + i64::from(picture.size.1)).min(height) {
            let from = (((y - at.1) * i64::from(picture.size.0) + left - at.0) as usize) * BYTES;
            let to = ((y * width + left) as usize) * BYTES;
            self.data[to..to + row].copy_from_slice(&picture.data[from..from + row]);
        }
    }

    fn blit_centered(&mut self, picture: &Self) {
        let middle = |outer: u32, inner: u32| (i64::from(outer) - i64::from(inner)) / 2;
        self.blit(
            picture,
            (
                middle(self.size.0, picture.size.0),
                middle(self.size.1, picture.size.1),
            ),
        );
    }
}

#[derive(Clone)]
pub(crate) struct Target {
    pub(crate) name: u32,
    pub(crate) physical: (u32, u32),
    pub(crate) rect: fit::Rect,
}

pub(crate) struct Job {
    pub(crate) path: PathBuf,
    /// Shown when the picture can't be opened.
    pub(crate) fallback: Option<PathBuf>,
    pub(crate) style: Style,
    pub(crate) targets: Vec<Target>,
    /// The session's first picture, which is kept for the next sign-in.
    pub(crate) first: bool,
}

pub(crate) enum Frames {
    Shared(Frame),
    Composed(Vec<(u32, Frame)>),
}

pub(crate) struct Look {
    pub(crate) samples: Vec<Rgb>,
    pub(crate) frames: Frames,
}

/// Opens and scales the picture, hands it to `shown`, and only then keeps it
/// for the next sign-in.
pub(crate) fn prepare(job: Job, shown: impl FnOnce(Job, Result<Look, Error>)) {
    let place = (job.first && shared(job.style))
        .then(|| cache::place(&job))
        .flatten();
    if let Some((frame, samples)) = place.as_deref().and_then(cache::load) {
        let frames = Frames::Shared(frame);
        return shown(job, Ok(Look { samples, frames }));
    }
    let mut look = drawn(&job, &job.path);
    let mut kept = None;
    match (&look, &job.fallback) {
        (Err(error), Some(fallback)) => {
            eprintln!("wallpaper: couldn't open {}: {error}", job.path.display());
            look = drawn(&job, fallback);
        }
        (Ok(look), _) => {
            if let (Some(place), Frames::Shared(frame)) = (place, &look.frames) {
                kept = frame
                    .share()
                    .ok()
                    .map(|frame| (place, frame, look.samples.clone()));
            }
        }
        _ => {}
    }
    shown(job, look);
    if let Some((place, frame, samples)) = kept
        && let Err(error) = cache::keep(&place, &frame, &samples)
    {
        eprintln!("wallpaper: the picture wasn't kept for the next sign-in: {error}");
    }
}

fn shared(style: Style) -> bool {
    matches!(style, Style::Zoom | Style::Stretched | Style::Spanned)
}

fn drawn(job: &Job, path: &Path) -> Result<Look, Error> {
    let displays: Vec<fit::Size> = job
        .targets
        .iter()
        .map(|target| (f64::from(target.physical.0), f64::from(target.physical.1)))
        .collect();
    if job.style == Style::Hidden {
        return composed(&job.targets, |_| Ok(()));
    }
    let picture = decode(path, &displays)?;
    let content = (f64::from(picture.width()), f64::from(picture.height()));
    if shared(job.style) {
        let layout = layout_size(&job.targets);
        let pixels = Pixels::from(match fit::reduced(content, job.style, &displays, layout) {
            Some((width, height)) => resized(&picture, (width as u32, height as u32))?,
            None => picture,
        });
        return Ok(Look {
            samples: pixels.samples(),
            frames: Frames::Shared(pixels.frame()?),
        });
    }
    if job.style == Style::Scaled {
        return composed(&job.targets, |page| {
            let area = (f64::from(page.size.0), f64::from(page.size.1));
            let (width, height) = fit::contain(content, area);
            let size = ((width as u32).max(1), (height as u32).max(1));
            page.blit_centered(&resized(&picture, size)?.into());
            Ok(())
        });
    }
    let whole = Pixels::from(picture);
    composed(&job.targets, |page| {
        if job.style == Style::Centered {
            page.blit_centered(&whole);
            return Ok(());
        }
        for y in (0..page.size.1).step_by(whole.size.1 as usize) {
            for x in (0..page.size.0).step_by(whole.size.0 as usize) {
                page.blit(&whole, (i64::from(x), i64::from(y)));
            }
        }
        Ok(())
    })
}

fn composed(
    targets: &[Target],
    draw: impl Fn(&mut Pixels) -> Result<(), Error>,
) -> Result<Look, Error> {
    let mut samples = Vec::new();
    let mut frames = Vec::with_capacity(targets.len());
    for target in targets {
        let mut page = Pixels::black(target.physical);
        draw(&mut page)?;
        if samples.is_empty() {
            samples = page.samples();
        }
        frames.push((target.name, page.frame()?));
    }
    Ok(Look {
        samples,
        frames: Frames::Composed(frames),
    })
}

fn layout_size(targets: &[Target]) -> fit::Size {
    let bounds = fit::bounds(&targets.iter().map(|target| target.rect).collect::<Vec<_>>());
    let scale = targets
        .iter()
        .map(|target| f64::from(target.physical.0) / target.rect[2])
        .fold(1.0, f64::max);
    (bounds[2] * scale, bounds[3] * scale)
}

fn resized(picture: &DynamicImage, size: (u32, u32)) -> Result<DynamicImage, Error> {
    let mut resized = DynamicImage::new(size.0, size.1, picture.color());
    Resizer::new().resize(
        picture,
        &mut resized,
        &ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3)),
    )?;
    Ok(resized)
}

fn decode(path: &Path, displays: &[fit::Size]) -> Result<DynamicImage, Error> {
    if ::pictures::is_svg(path)? {
        svg(path, displays)
    } else {
        ::pictures::decode(path)
    }
}

fn svg(path: &Path, displays: &[fit::Size]) -> Result<DynamicImage, Error> {
    let tree = resvg::usvg::Tree::from_data(
        &std::fs::read(path)?,
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )?;
    let natural = tree.size();
    let scale = displays
        .iter()
        .map(|display| {
            (display.0 / f64::from(natural.width())).max(display.1 / f64::from(natural.height()))
        })
        .fold(1.0, f64::max) as f32;
    let size = (
        ((natural.width() * scale).ceil() as u32).max(1),
        ((natural.height() * scale).ceil() as u32).max(1),
    );
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size.0, size.1).ok_or("the picture has no size")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut data = pixmap.take();
    for pixel in data.as_chunks_mut::<BYTES>().0 {
        pixel[3] = u8::MAX;
    }
    let drawing = RgbaImage::from_raw(size.0, size.1, data).expect("a pixmap has all its pixels");
    Ok(DynamicImage::ImageRgba8(drawing))
}
