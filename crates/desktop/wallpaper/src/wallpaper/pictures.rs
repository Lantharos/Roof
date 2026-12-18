use std::path::{Path, PathBuf};

use fast_image_resize::images::{Image, ImageRef};
use fast_image_resize::{FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer};
use image::{DynamicImage, ImageDecoder, ImageReader};
use wallpaper::{Style, fit};

use crate::wallpaper::Error;

const BYTES: usize = 4;

pub(crate) struct Pixels {
    pub(crate) size: (u32, u32),
    pub(crate) data: Vec<u8>,
}

impl Pixels {
    fn black(size: (u32, u32)) -> Self {
        let mut data = vec![0; size.0 as usize * size.1 as usize * BYTES];
        for pixel in data.as_chunks_mut::<BYTES>().0 {
            pixel[3] = u8::MAX;
        }
        Self { size, data }
    }

    fn resized(&self, size: (u32, u32)) -> Result<Self, Error> {
        if size == self.size {
            return Ok(Self {
                size,
                data: self.data.clone(),
            });
        }
        let source = ImageRef::new(self.size.0, self.size.1, &self.data, PixelType::U8x4)?;
        let mut resized = Image::new(size.0, size.1, PixelType::U8x4);
        Resizer::new().resize(
            &source,
            &mut resized,
            &ResizeOptions::new()
                .resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3))
                .use_alpha(false),
        )?;
        Ok(Self {
            size,
            data: resized.into_vec(),
        })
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
}

#[derive(Clone)]
pub(crate) struct Target {
    pub(crate) name: u32,
    pub(crate) physical: (u32, u32),
    pub(crate) rect: fit::Rect,
}

pub(crate) struct Job {
    pub(crate) path: PathBuf,
    pub(crate) style: Style,
    pub(crate) targets: Vec<Target>,
}

pub(crate) enum Look {
    Shared(Pixels),
    Composed(Vec<(u32, Pixels)>),
}

pub(crate) fn prepare(job: &Job) -> Result<Look, Error> {
    if job.style == Style::Hidden {
        return Ok(Look::Composed(
            job.targets
                .iter()
                .map(|target| (target.name, Pixels::black(target.physical)))
                .collect(),
        ));
    }
    let displays: Vec<fit::Size> = job
        .targets
        .iter()
        .map(|target| (f64::from(target.physical.0), f64::from(target.physical.1)))
        .collect();
    let picture = decode(&job.path, &displays)?;
    let content = (f64::from(picture.size.0), f64::from(picture.size.1));
    let layout = layout_size(&job.targets);
    match job.style {
        Style::Zoom | Style::Stretched | Style::Spanned => {
            let reduced = fit::reduced(content, job.style, &displays, layout);
            Ok(Look::Shared(match reduced {
                Some((width, height)) => picture.resized((width as u32, height as u32))?,
                None => picture,
            }))
        }
        Style::Scaled | Style::Centered | Style::Tiled | Style::Hidden => job
            .targets
            .iter()
            .map(|target| Ok((target.name, compose(&picture, job.style, target.physical)?)))
            .collect::<Result<_, Error>>()
            .map(Look::Composed),
    }
}

fn layout_size(targets: &[Target]) -> fit::Size {
    let bounds = fit::bounds(&targets.iter().map(|target| target.rect).collect::<Vec<_>>());
    let scale = targets
        .iter()
        .map(|target| f64::from(target.physical.0) / target.rect[2])
        .fold(1.0, f64::max);
    (bounds[2] * scale, bounds[3] * scale)
}

fn compose(picture: &Pixels, style: Style, size: (u32, u32)) -> Result<Pixels, Error> {
    let mut composed = Pixels::black(size);
    let area = (f64::from(size.0), f64::from(size.1));
    let content = (f64::from(picture.size.0), f64::from(picture.size.1));
    let centered = |inner: (u32, u32)| {
        (
            (i64::from(size.0) - i64::from(inner.0)) / 2,
            (i64::from(size.1) - i64::from(inner.1)) / 2,
        )
    };
    match style {
        Style::Scaled => {
            let (width, height) = fit::contain(content, area);
            let fitted = picture.resized(((width as u32).max(1), (height as u32).max(1)))?;
            composed.blit(&fitted, centered(fitted.size));
        }
        Style::Centered => composed.blit(picture, centered(picture.size)),
        Style::Tiled => {
            for y in (0..size.1).step_by(picture.size.1 as usize) {
                for x in (0..size.0).step_by(picture.size.0 as usize) {
                    composed.blit(picture, (i64::from(x), i64::from(y)));
                }
            }
        }
        _ => {}
    }
    Ok(composed)
}

fn decode(path: &Path, displays: &[fit::Size]) -> Result<Pixels, Error> {
    if path.extension().is_some_and(|extension| extension == "svg") {
        return svg(path, displays);
    }
    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    let rgba = image.into_rgba8();
    let size = rgba.dimensions();
    let mut data = rgba.into_raw();
    for pixel in data.as_chunks_mut::<BYTES>().0 {
        let alpha = pixel[3];
        if alpha == u8::MAX {
            pixel.swap(0, 2);
        } else {
            let alpha = u16::from(alpha);
            let over_black = |channel: u8| ((u16::from(channel) * alpha + 127) / 255) as u8;
            *pixel = [
                over_black(pixel[2]),
                over_black(pixel[1]),
                over_black(pixel[0]),
                u8::MAX,
            ];
        }
    }
    Ok(Pixels { size, data })
}

fn svg(path: &Path, displays: &[fit::Size]) -> Result<Pixels, Error> {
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
        *pixel = [pixel[2], pixel[1], pixel[0], u8::MAX];
    }
    Ok(Pixels { size, data })
}
