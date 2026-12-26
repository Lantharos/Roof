//! Opens the pictures people choose, whatever their format. PNG, JPEG and WebP
//! are read here, everything else by glycin's sandboxed loaders.

pub mod kept;

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use futures_lite::future::block_on;
use glycin::{Loader, MainContextSelector, MemoryFormatSelection};
use image::{DynamicImage, ImageDecoder, ImageReader, RgbaImage};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

const HEAD: u64 = 4096;

enum Format {
    Svg,
    Common,
    Other,
}

fn format(path: &Path) -> Result<Format, Error> {
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err("it isn't a regular file".into());
    }
    let mut head = Vec::new();
    file.take(HEAD).read_to_end(&mut head)?;
    if image::guess_format(&head).is_ok_and(|format| format.reading_enabled()) {
        return Ok(Format::Common);
    }
    let text = head.trim_ascii_start();
    let text = text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text);
    let svg = text.starts_with(b"<") && text.windows(4).any(|tag| tag == b"<svg");
    Ok(if svg { Format::Svg } else { Format::Other })
}

pub fn is_svg(path: &Path) -> Result<bool, Error> {
    Ok(matches!(format(path)?, Format::Svg))
}

/// Whether every part of the system can read the picture, without `decode`.
pub fn is_common(path: &Path) -> Result<bool, Error> {
    Ok(matches!(format(path)?, Format::Common))
}

/// The picture's pixels, turned the way it was taken.
pub fn decode(path: &Path) -> Result<DynamicImage, Error> {
    match format(path)? {
        Format::Common => {
            let file = BufReader::new(File::open(path)?);
            let mut decoder = ImageReader::new(file)
                .with_guessed_format()?
                .into_decoder()?;
            let orientation = decoder.orientation()?;
            let mut picture = DynamicImage::from_decoder(decoder)?;
            picture.apply_orientation(orientation);
            Ok(picture)
        }
        Format::Svg | Format::Other => loaded(path),
    }
}

fn loaded(path: &Path) -> Result<DynamicImage, Error> {
    let mut loader = Loader::new(gio::File::for_path(path));
    loader
        .accepted_memory_formats(MemoryFormatSelection::R8g8b8a8)
        .main_context_selector(MainContextSelector::Managed);
    let frame = block_on(async { loader.load().await?.next_frame().await })?;
    let (width, height) = (frame.width(), frame.height());
    let row = width as usize * 4;
    let mut pixels = Vec::with_capacity(row * height as usize);
    for line in frame
        .buf_slice()
        .chunks(frame.stride() as usize)
        .take(height as usize)
    {
        pixels.extend_from_slice(&line[..row]);
    }
    RgbaImage::from_raw(width, height, pixels)
        .map(DynamicImage::ImageRgba8)
        .ok_or_else(|| "the loader sent too few pixels".into())
}

/// The picture as an image Adler draws; `svg_size` is the longest edge of a
/// drawing.
pub fn open(path: &Path, svg_size: u32) -> Result<adler_scene::Image, Error> {
    if is_svg(path)? {
        return adler_scene::Image::styled_svg(&std::fs::read(path)?, svg_size, "")
            .map_err(|error| error.to_string().into());
    }
    let mut pixels = decode(path)?.into_rgba8();
    let (width, height) = pixels.dimensions();
    if width == 0 || height == 0 {
        return Err("the picture has no size".into());
    }
    for pixel in pixels.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        if alpha == u16::from(u8::MAX) {
            continue;
        }
        for channel in &mut pixel.0[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    Ok(adler_scene::Image::from_premultiplied(
        width,
        height,
        pixels.into_raw(),
    ))
}
