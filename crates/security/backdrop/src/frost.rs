use adler::Image;

use super::flutes::fluted;
use super::glass::Glass;

const BOX_PASSES: usize = 3;

pub(crate) struct Pixels {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) rgb: Vec<[f32; 3]>,
}

impl Pixels {
    pub(crate) fn samples(&self) -> Vec<[u8; 3]> {
        let grid = tones::GRID as usize;
        let at = |step, size| (2 * step + 1) * size / (2 * grid);
        (0..grid * grid)
            .map(|cell| {
                let x = at(cell % grid, self.width);
                let y = at(cell / grid, self.height);
                self.rgb[y * self.width + x].map(|channel| (channel * 255.0).round() as u8)
            })
            .collect()
    }
}

pub(crate) fn covering(
    image: &Image,
    (width, height): (u32, u32),
    shrink: u32,
    focus: [f32; 2],
) -> Pixels {
    let (width, height) = (
        width.div_ceil(shrink).max(1) as usize,
        height.div_ceil(shrink).max(1) as usize,
    );
    let (source_width, source_height) = (image.width as f32, image.height as f32);
    let scale = (source_width / width as f32).min(source_height / height as f32);
    let (left, top) = (
        (source_width - width as f32 * scale) * focus[0],
        (source_height - height as f32 * scale) * focus[1],
    );
    let mut rgb = Vec::with_capacity(width * height);
    for y in 0..height {
        let (y0, y1) = span(top + y as f32 * scale, scale, image.height);
        for x in 0..width {
            let (x0, x1) = span(left + x as f32 * scale, scale, image.width);
            rgb.push(average(image, x0..x1, y0..y1));
        }
    }
    Pixels { width, height, rgb }
}

fn span(start: f32, length: f32, limit: u32) -> (usize, usize) {
    let first = (start.floor() as usize).min(limit as usize - 1);
    let last = ((start + length).ceil() as usize).clamp(first + 1, limit as usize);
    (first, last)
}

fn average(
    image: &Image,
    columns: std::ops::Range<usize>,
    rows: std::ops::Range<usize>,
) -> [f32; 3] {
    let mut sum = [0.0; 3];
    let count = (columns.len() * rows.len()) as f32;
    for y in rows {
        let row = y * image.width as usize;
        for x in columns.clone() {
            let pixel = &image.pixels[(row + x) * 4..][..3];
            for (total, &channel) in sum.iter_mut().zip(pixel) {
                *total += f32::from(channel) / 255.0;
            }
        }
    }
    sum.map(|total| total / count)
}

pub(crate) fn frosted(mut pixels: Pixels, glass: &Glass, dark: bool) -> (u32, u32, Vec<u8>) {
    let radius = box_radius(glass.radius / 2.0 / glass.shrink as f32);
    if radius > 0 {
        for _ in 0..BOX_PASSES {
            blur_rows(&mut pixels, radius);
            blur_columns(&mut pixels, radius);
        }
    }
    if glass.fluted {
        pixels.rgb = fluted(&pixels, dark);
    }
    let rgba = pixels
        .rgb
        .iter()
        .flat_map(|&color| {
            let [red, green, blue] =
                finish(color, glass).map(|value| (value.clamp(0.0, 1.0) * 255.0).round() as u8);
            [red, green, blue, 255]
        })
        .collect();
    (pixels.width as u32, pixels.height as u32, rgba)
}

fn finish(color: [f32; 3], glass: &Glass) -> [f32; 3] {
    let luminance = 0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2];
    let mut color = color
        .map(|channel| (luminance + (channel - luminance) * glass.saturation) * glass.brightness);
    if let Some((wash, alpha)) = glass.wash {
        for (channel, &washed) in color.iter_mut().zip(&wash) {
            *channel = *channel * (1.0 - alpha) + washed * alpha;
        }
    }
    color
}

fn box_radius(sigma: f32) -> usize {
    let passes = BOX_PASSES as f32;
    (((12.0 * sigma * sigma / passes + 1.0).sqrt() - 1.0) / 2.0).round() as usize
}

fn blur_rows(pixels: &mut Pixels, radius: usize) {
    let width = pixels.width;
    let mut line = vec![[0.0; 3]; width];
    for row in pixels.rgb.chunks_exact_mut(width) {
        blur_line(row.iter().copied(), &mut line, radius);
        row.copy_from_slice(&line);
    }
}

fn blur_columns(pixels: &mut Pixels, radius: usize) {
    let (width, height) = (pixels.width, pixels.height);
    let mut line = vec![[0.0; 3]; height];
    for x in 0..width {
        blur_line(
            (0..height).map(|y| pixels.rgb[y * width + x]),
            &mut line,
            radius,
        );
        for (y, &color) in line.iter().enumerate() {
            pixels.rgb[y * width + x] = color;
        }
    }
}

fn blur_line(source: impl Iterator<Item = [f32; 3]>, out: &mut [[f32; 3]], radius: usize) {
    let values: Vec<[f32; 3]> = source.collect();
    let length = values.len();
    let at = |index: isize| values[index.clamp(0, length as isize - 1) as usize];
    let window = (2 * radius + 1) as f32;
    let mut sum = [0.0; 3];
    for offset in -(radius as isize)..=radius as isize {
        add(&mut sum, at(offset), 1.0);
    }
    for (index, slot) in out.iter_mut().enumerate() {
        *slot = sum.map(|total| total / window);
        let index = index as isize;
        add(&mut sum, at(index + radius as isize + 1), 1.0);
        add(&mut sum, at(index - radius as isize), -1.0);
    }
}

fn add(sum: &mut [f32; 3], color: [f32; 3], sign: f32) {
    for (total, channel) in sum.iter_mut().zip(color) {
        *total += channel * sign;
    }
}
