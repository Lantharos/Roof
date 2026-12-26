use crate::Error;
use image::{
    AnimationDecoder, DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbaImage,
    codecs::{gif::GifDecoder, webp::WebPDecoder},
    imageops,
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs::File,
    io::BufReader,
    sync::{Arc, Mutex},
};
use tempfile::NamedTempFile;

const CELL: u32 = 128;
const CAP: usize = 64;

#[derive(Clone, Default)]
pub(super) struct Atlases(Arc<Mutex<HashMap<u64, NamedTempFile>>>);

fn small(image: DynamicImage) -> RgbaImage {
    image
        .resize(CELL, CELL, imageops::FilterType::Triangle)
        .into_rgba8()
}
fn animation<'a>(
    mut decoder: impl AnimationDecoder<'a> + ImageDecoder,
    limit: usize,
    limits: Limits,
) -> Result<Vec<(RgbaImage, f32)>, Error> {
    decoder.set_limits(limits)?;
    decoder
        .into_frames()
        .take(limit)
        .map(|frame| {
            let frame = frame?;
            let (n, d) = frame.delay().numer_denom_ms();
            Ok((
                small(DynamicImage::ImageRgba8(frame.into_buffer())),
                (n as f32 / d as f32).clamp(20., 1000.),
            ))
        })
        .collect()
}
fn picture(path: &str, limit: usize) -> Result<Vec<(RgbaImage, f32)>, Error> {
    let path = std::path::Path::new(path);
    if path.extension().is_some_and(|extension| extension == "svg") {
        return Ok(vec![(
            super::icon::svg(path, CELL).ok_or("invalid SVG")?,
            0.,
        )]);
    }
    let mut limits = Limits::default();
    limits.max_alloc = Some(64 << 20);
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    let mut input = ImageReader::new(BufReader::new(File::open(path)?)).with_guessed_format()?;
    match input.format() {
        Some(ImageFormat::Gif) => animation(GifDecoder::new(input.into_inner())?, limit, limits),
        Some(ImageFormat::WebP) => {
            let mut decoder = WebPDecoder::new(input.into_inner())?;
            if decoder.has_animation() {
                animation(decoder, limit, limits)
            } else {
                decoder.set_limits(limits)?;
                Ok(vec![(small(DynamicImage::from_decoder(decoder)?), 0.)])
            }
        }
        _ => {
            input.limits(limits);
            Ok(vec![(small(input.decode()?), 0.)])
        }
    }
}
impl Atlases {
    pub(super) fn pack(&self, id: u64, paths: Vec<String>) -> Result<Value, Error> {
        let mut frames = Vec::new();
        let mut pictures = Vec::new();
        for (index, path) in paths.iter().enumerate() {
            let after = paths.len() - index - 1;
            let images = picture(path, 16.min(CAP - after - frames.len()))?;
            let Some((first, _)) = images.first() else {
                continue;
            };
            let ms: f32 = images.iter().map(|p| p.1).sum();
            let rate = if images.len() > 1 {
                1000. * images.len() as f32 / ms
            } else {
                0.
            };
            pictures.extend([
                frames.len() as f32,
                images.len() as f32,
                rate,
                first.width() as f32 / first.height() as f32,
            ]);
            frames.extend(images);
        }
        let count = pictures.len() / 4;
        if count == 0 {
            return Err("no pictures in atlas".into());
        }
        let columns = 8.min(frames.len() as u32);
        let rows = (frames.len() as u32).div_ceil(columns);
        let mut output = RgbaImage::new(columns * CELL, rows * CELL);
        for (index, (frame, _)) in frames.iter().enumerate() {
            let x = (index as u32 % columns) * CELL + (CELL - frame.width()) / 2;
            let y = (index as u32 / columns) * CELL + (CELL - frame.height()) / 2;
            imageops::replace(&mut output, frame, x.into(), y.into());
        }
        let mut file = NamedTempFile::new_in(
            std::env::var_os("XDG_RUNTIME_DIR").ok_or("no runtime directory")?,
        )?;
        output.write_to(file.as_file_mut(), ImageFormat::Png)?;
        let result =
            json!({"file":file.path(),"pictures":pictures,"grid":[columns,rows],"count":count});
        self.0.lock().expect("never poisoned").insert(id, file);
        Ok(result)
    }
    pub(super) fn forget(&self, id: u64) {
        self.0.lock().expect("never poisoned").remove(&id);
    }
}
