use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use adler_scene::Image;
use png::{ColorType, Transformations};

use crate::wallpaper::Error;

const SUBSAMPLE_BITS: u32 = 4;
const SUBSAMPLE: usize = 1 << SUBSAMPLE_BITS;
const SUBSAMPLE_MASK: i64 = SUBSAMPLE as i64 - 1;
const SCALE_SHIFT: u32 = 16;

pub(in super::super) struct Raster {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) alpha: bool,
    pub(in super::super) rgba: Vec<[u8; 4]>,
}

impl Raster {
    pub(super) fn of(image: &Image) -> Self {
        let rgba = image
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[red, green, blue, alpha]| {
                let straight = |channel: u8| {
                    if alpha == 0 {
                        0
                    } else {
                        ((u16::from(channel) * 255 + u16::from(alpha) / 2) / u16::from(alpha))
                            .min(255) as u8
                    }
                };
                [straight(red), straight(green), straight(blue), alpha]
            })
            .collect();
        Self {
            width: image.width as usize,
            height: image.height as usize,
            alpha: true,
            rgba,
        }
    }

    pub(in super::super) fn open(path: &Path) -> Result<Self, Error> {
        if path.extension().is_some_and(|extension| extension == "png") {
            return Self::open_png(path);
        }
        let decoded = image::ImageReader::open(path)?
            .with_guessed_format()?
            .decode()?;
        let alpha = decoded.color().has_alpha();
        let decoded = decoded.into_rgba8();
        Ok(Self {
            width: decoded.width() as usize,
            height: decoded.height() as usize,
            alpha,
            rgba: decoded.into_raw().as_chunks::<4>().0.to_vec(),
        })
    }

    fn open_png(path: &Path) -> Result<Self, Error> {
        let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
        let mut reader = decoder.read_info()?;
        let mut buffer = vec![0; reader.output_buffer_size().ok_or("the icon is too large")?];
        let frame = reader.next_frame(&mut buffer)?;
        let bytes = &buffer[..frame.buffer_size()];
        let rgba: Vec<[u8; 4]> = match frame.color_type {
            ColorType::Rgba => bytes.as_chunks::<4>().0.to_vec(),
            ColorType::Rgb => bytes
                .as_chunks::<3>()
                .0
                .iter()
                .map(|&[red, green, blue]| [red, green, blue, 255])
                .collect(),
            ColorType::GrayscaleAlpha => bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&[grey, alpha]| [grey, grey, grey, alpha])
                .collect(),
            ColorType::Grayscale | ColorType::Indexed => {
                bytes.iter().map(|&grey| [grey, grey, grey, 255]).collect()
            }
        };
        Ok(Self {
            width: frame.width as usize,
            height: frame.height as usize,
            alpha: matches!(
                frame.color_type,
                ColorType::Rgba | ColorType::GrayscaleAlpha
            ),
            rgba,
        })
    }

    pub(super) fn fitted(self, size: usize) -> Self {
        let largest = self.width.max(self.height);
        if largest == 0 {
            return self;
        }
        let scale = size as f64 / largest as f64;
        if scale == 1.0 {
            return self;
        }
        let width = ((0.5 + self.width as f64 * scale) as usize).max(1);
        let height = ((0.5 + self.height as f64 * scale) as usize).max(1);
        self.scaled(width, height)
    }

    fn scaled(self, width: usize, height: usize) -> Self {
        let x = Dimension::bilinear(width as f64 / self.width as f64);
        let y = Dimension::bilinear(height as f64 / self.height as f64);
        let table = filter_table(&x, &y);
        let taps = x.taps * y.taps;
        let rounding = match (self.alpha, taps) {
            (true, _) => Rounding::Alpha,
            (false, 4) => Rounding::Nearest,
            (false, _) => Rounding::Up,
        };
        let x_step = (f64::from(1 << SCALE_SHIFT) / x.scale) as i64;
        let y_step = (f64::from(1 << SCALE_SHIFT) / y.scale) as i64;
        let x_offset = (x.offset * f64::from(1 << SCALE_SHIFT)).floor() as i64;
        let run_end = ((self.width as i64 - x.taps as i64 + 1) << SCALE_SHIFT) - x_offset;
        let run_end = floor_div(run_end + x_step - 1, x_step).min(width as i64);
        let mut row_position = (y.offset * f64::from(1 << SCALE_SHIFT)).floor() as i64;
        let mut rgba = Vec::with_capacity(width * height);
        for _ in 0..height {
            let first_row = row_position >> SCALE_SHIFT;
            let rows: Vec<usize> = (0..y.taps as i64)
                .map(|tap| (first_row + tap).clamp(0, self.height as i64 - 1) as usize)
                .collect();
            let row_phase = phase(row_position);
            let mut position = x_offset;
            for column in 0..width as i64 {
                let weights = &table[(row_phase * SUBSAMPLE + phase(position)) * taps..][..taps];
                let first_column = position >> SCALE_SHIFT;
                let edge = first_column < 0 || column >= run_end;
                rgba.push(self.pixel(weights, &rows, first_column, x.taps, rounding.at(edge)));
                position += x_step;
            }
            row_position += y_step;
        }
        Self {
            width,
            height,
            alpha: self.alpha,
            rgba,
        }
    }

    fn pixel(
        &self,
        weights: &[i32],
        rows: &[usize],
        first_column: i64,
        columns: usize,
        rounding: Rounding,
    ) -> [u8; 4] {
        let (mut red, mut green, mut blue, mut alpha) = (0u32, 0u32, 0u32, 0u32);
        for (row_index, row) in rows.iter().enumerate() {
            for column in 0..columns {
                let x = (first_column + column as i64).clamp(0, self.width as i64 - 1) as usize;
                let [r, g, b, a] = self.rgba[row * self.width + x];
                let weight = weights[row_index * columns + column] as u32;
                let taken = match rounding {
                    Rounding::Alpha => u32::from(a).wrapping_mul(weight),
                    Rounding::Edge => 0xff_u32.wrapping_mul(weight),
                    Rounding::Nearest | Rounding::Up => weight,
                };
                red = red.wrapping_add(taken.wrapping_mul(u32::from(r)));
                green = green.wrapping_add(taken.wrapping_mul(u32::from(g)));
                blue = blue.wrapping_add(taken.wrapping_mul(u32::from(b)));
                alpha = alpha.wrapping_add(taken);
            }
        }
        let opaque = |round: u32, shift: u32| {
            let channel = |sum: u32| (sum.wrapping_add(round) >> shift) as u8;
            [channel(red), channel(green), channel(blue), 255]
        };
        match rounding {
            Rounding::Nearest => opaque(0x8000, 16),
            Rounding::Up => opaque(0xffff, 16),
            Rounding::Edge => opaque(0xff_ffff, 24),
            Rounding::Alpha => match alpha {
                0 => [0; 4],
                0xff_0000 => [
                    (red / 0xff_0000) as u8,
                    (green / 0xff_0000) as u8,
                    (blue / 0xff_0000) as u8,
                    255,
                ],
                _ => {
                    let inverse = 1.0 / f64::from(alpha);
                    let channel = |sum: u32| (f64::from(sum) * inverse) as u8;
                    [
                        channel(red),
                        channel(green),
                        channel(blue),
                        (alpha >> 16) as u8,
                    ]
                }
            },
        }
    }
}

#[derive(Clone, Copy)]
enum Rounding {
    Alpha,
    Edge,
    Nearest,
    Up,
}

impl Rounding {
    fn at(self, edge: bool) -> Self {
        match self {
            Self::Alpha => Self::Alpha,
            _ if edge => Self::Edge,
            interior => interior,
        }
    }
}

fn phase(position: i64) -> usize {
    ((position >> (SCALE_SHIFT - SUBSAMPLE_BITS)) & SUBSAMPLE_MASK) as usize
}

fn floor_div(numerator: i64, denominator: i64) -> i64 {
    if numerator > 0 {
        numerator / denominator
    } else {
        (numerator - denominator + 1) / denominator
    }
}

struct Dimension {
    scale: f64,
    taps: usize,
    offset: f64,
    weights: Vec<f64>,
}

impl Dimension {
    fn bilinear(scale: f64) -> Self {
        let (taps, offset) = if scale > 1.0 {
            (2, 0.5 * (1.0 / scale - 1.0))
        } else {
            ((1.0 + 1.0 / scale).ceil() as usize, 0.0)
        };
        let mut weights = Vec::with_capacity(SUBSAMPLE * taps);
        for phase in 0..SUBSAMPLE {
            let x = phase as f64 / SUBSAMPLE as f64;
            for tap in 0..taps {
                let i = tap as f64;
                weights.push(if scale > 1.0 {
                    ((if tap == 0 { 1.0 - x } else { x }) / scale) * scale
                } else {
                    let end = x + 1.0 / scale;
                    if i < x {
                        if i + 1.0 > x {
                            ((i + 1.0).min(end) - x) * scale
                        } else {
                            0.0
                        }
                    } else if end > i {
                        ((i + 1.0).min(end) - i) * scale
                    } else {
                        0.0
                    }
                });
            }
        }
        Self {
            scale,
            taps,
            offset,
            weights,
        }
    }
}

fn filter_table(x: &Dimension, y: &Dimension) -> Vec<i32> {
    let taps = x.taps * y.taps;
    let mut table = vec![0; SUBSAMPLE * SUBSAMPLE * taps];
    for row_phase in 0..SUBSAMPLE {
        for column_phase in 0..SUBSAMPLE {
            let weights = &mut table[(row_phase * SUBSAMPLE + column_phase) * taps..][..taps];
            let mut total = 0;
            for row in 0..y.taps {
                for column in 0..x.taps {
                    let weight = x.weights[column_phase * x.taps + column]
                        * y.weights[row_phase * y.taps + row]
                        * 65536.0
                        + 0.5;
                    total += weight as i32;
                    weights[row * x.taps + column] = weight as i32;
                }
            }
            correct_total(weights, total);
        }
    }
    table
}

fn correct_total(weights: &mut [i32], total: i32) {
    let correction = 65536 - total;
    if correction == 0 {
        return;
    }
    let mut remaining = correction;
    let mut divisor = 1;
    let mut step = correction;
    while step != 0 && remaining != 0 {
        for index in (0..weights.len()).rev() {
            if step == 0 || remaining == 0 {
                break;
            }
            if weights[index] + step >= 0 {
                weights[index] += step;
                remaining -= step;
                if (0 < remaining && remaining < step) || (0 > remaining && remaining > step) {
                    step = remaining;
                }
            }
        }
        divisor += 1;
        step = correction / divisor;
    }
}
