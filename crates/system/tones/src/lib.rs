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
    let at =
        |step: u32, size: usize| ((f64::from(step) + 0.5) * size as f64 / f64::from(GRID)) as usize;
    (0..GRID)
        .flat_map(|row| (0..GRID).map(move |column| (row, column)))
        .map(|(row, column)| {
            let offset = (at(row, height) * width + at(column, width)) * 4;
            [pixels[offset], pixels[offset + 1], pixels[offset + 2]]
        })
        .collect()
}
