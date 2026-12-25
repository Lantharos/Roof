use adler::{Color, InkStyle, Sample, Stroke};
use image::RgbaImage;
use serde::Deserialize;
use tiny_skia::{IntSize, Pixmap, Transform};

#[derive(Deserialize)]
pub(crate) struct Drawn {
    color: String,
    width: f32,
    opacity: f32,
    pressure: bool,
    points: Vec<f32>,
}

impl Drawn {
    fn stroke(&self) -> Stroke {
        let rgb = self
            .color
            .strip_prefix('#')
            .and_then(|digits| u32::from_str_radix(digits, 16).ok())
            .unwrap_or_default();
        let mut stroke = Stroke::new(InkStyle {
            color: Color::hex(rgb),
            width: self.width,
            pressure: self.pressure,
            opacity: self.opacity,
        });
        for &[x, y, pressure] in self.points.as_chunks::<3>().0 {
            stroke.add(Sample { x, y, pressure });
        }
        stroke
    }
}

pub(crate) fn draw_on(picture: RgbaImage, strokes: &[Drawn], transform: Transform) -> RgbaImage {
    let (width, height) = picture.dimensions();
    let mut rgba = picture.into_raw();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    let size = IntSize::from_wh(width, height).expect("pictures have a size");
    let mut pixmap = Pixmap::from_vec(rgba, size).expect("the pixels fill the picture");
    let mut target = pixmap.as_mut();
    for drawn in strokes {
        drawn.stroke().paint(&mut target, transform);
    }
    RgbaImage::from_raw(width, height, pixmap.take_demultiplied()).expect("the size is the same")
}
