//! The accent and palettes Luft takes from a wallpaper, shared by the
//! wallpaper part and the login screen.

pub mod color;
pub mod palette;
pub mod seeds;

use color::Rgb;

/// How many samples a picture gives across and down.
pub const GRID: u32 = 48;

/// The picture's colours at the centres of a `GRID` by `GRID` grid, row by
/// row, from its RGBA `pixels`.
pub fn samples(width: u32, height: u32, pixels: &[u8]) -> Vec<Rgb> {
    let (width, height) = (width as usize, height as usize);
    let Some(expected) = width.checked_mul(height).and_then(|n| n.checked_mul(4)) else {
        return Vec::new();
    };
    if width == 0 || height == 0 || pixels.len() < expected {
        return Vec::new();
    }
    let at = |step: u32, size: usize| {
        (((f64::from(step) + 0.5) * size as f64 / f64::from(GRID)) as usize).min(size - 1)
    };
    let mut out = Vec::with_capacity((GRID * GRID) as usize);
    for row in 0..GRID {
        let y = at(row, height) * width;
        for column in 0..GRID {
            let offset = (y + at(column, width)) * 4;
            out.push([pixels[offset], pixels[offset + 1], pixels[offset + 2]]);
        }
    }
    out
}
