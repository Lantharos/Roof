use super::raster::Raster;

const OPAQUE: u8 = 230;
const VISIBLE: f32 = 8.0;
const PLATE_COVERAGE: f64 = 0.4;
const PLATE_SHARE: f64 = 0.3;
const PLATE_SAMPLES: usize = 20;
const PLATE_AGREEMENT: f64 = 0.7;
const PLATE_MATCH: f32 = 0.12;
const PLATE_NEAR: f32 = 0.1;
const PLATE_FAR: f32 = 0.24;
const GLYPH_REMAINDER: f64 = 0.02;
const TONE_BINS: usize = 64;
const TONE_RANGE: f32 = 0.2;

type Rgb = [f32; 3];

pub(super) struct Bounds {
    pub(super) left: usize,
    pub(super) top: usize,
    pub(super) width: usize,
    pub(super) height: usize,
}

pub(super) struct Mask {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) coverage: Vec<u8>,
    pub(super) grey: Vec<u8>,
    pub(super) bounds: Bounds,
}

impl Mask {
    fn new(pixels: &Raster, alpha: &[f32], level: impl Fn(usize) -> f32, bounds: Bounds) -> Self {
        let (coverage, grey) = (0..alpha.len())
            .map(|index| {
                let covered = alpha[index];
                (
                    (covered * 255.0).round() as u8,
                    (level(index) * covered * 255.0).round() as u8,
                )
            })
            .unzip();
        Self {
            width: pixels.width,
            height: pixels.height,
            coverage,
            grey,
            bounds,
        }
    }
}

impl Raster {
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        self.rgba[y * self.width + x]
    }

    fn opaque(&self, x: usize, y: usize) -> bool {
        self.at(x, y)[3] >= OPAQUE
    }
}

fn rgb([red, green, blue, _]: [u8; 4]) -> Rgb {
    [red, green, blue].map(|channel| f32::from(channel) / 255.0)
}

fn tone_of([red, green, blue, _]: [u8; 4]) -> f32 {
    (0.2126 * f32::from(red) + 0.7152 * f32::from(green) + 0.0722 * f32::from(blue)) / 255.0
}

fn distance(first: Rgb, second: Rgb) -> f32 {
    first
        .iter()
        .zip(second)
        .map(|(a, b)| (a - b) * (a - b))
        .sum::<f32>()
        .sqrt()
}

fn smoothstep(low: f32, high: f32, value: f32) -> f32 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn edge_samples(pixels: &Raster) -> Vec<Rgb> {
    let inset = (pixels.width / 20).max(2) as isize;
    let (width, height) = (pixels.width as isize, pixels.height as isize);
    let mut samples = Vec::new();
    for line in 0..PLATE_SAMPLES / 4 {
        let fraction = 0.3 + line as f32 * 0.1;
        let row = (height as f32 * fraction) as isize;
        let column = (width as f32 * fraction) as isize;
        for (mut x, mut y, dx, dy) in [
            (0, row, 1, 0),
            (width - 1, row, -1, 0),
            (column, 0, 0, 1),
            (column, height - 1, 0, -1),
        ] {
            let inside = |x: isize, y: isize| x >= 0 && y >= 0 && x < width && y < height;
            while inside(x, y) && !pixels.opaque(x as usize, y as usize) {
                x += dx;
                y += dy;
            }
            x += dx * inset;
            y += dy * inset;
            if inside(x, y) && pixels.opaque(x as usize, y as usize) {
                samples.push(rgb(pixels.at(x as usize, y as usize)));
            }
        }
    }
    samples
}

fn find_plate(pixels: &Raster) -> Option<Rgb> {
    let total = pixels.width * pixels.height;
    let opaque = pixels
        .rgba
        .iter()
        .filter(|pixel| pixel[3] >= OPAQUE)
        .count();
    if (opaque as f64) < total as f64 * PLATE_COVERAGE {
        return None;
    }
    let samples = edge_samples(pixels);
    let (mut best, mut best_count) = (0, 0);
    for (candidate, sample) in samples.iter().enumerate() {
        let agreeing = samples
            .iter()
            .filter(|other| distance(*sample, **other) <= PLATE_MATCH)
            .count();
        if agreeing > best_count {
            best = candidate;
            best_count = agreeing;
        }
    }
    if (best_count as f64) < PLATE_SAMPLES as f64 * PLATE_AGREEMENT {
        return None;
    }
    let mut plate = [0.0f32; 3];
    for sample in samples
        .iter()
        .filter(|sample| distance(samples[best], **sample) <= PLATE_MATCH)
    {
        for (channel, value) in plate.iter_mut().zip(sample) {
            *channel += value / best_count as f32;
        }
    }
    let (mut matching, mut remainder) = (0usize, 0usize);
    for pixel in pixels.rgba.iter().filter(|pixel| pixel[3] >= OPAQUE) {
        let away = distance(rgb(*pixel), plate);
        matching += usize::from(away <= PLATE_MATCH);
        remainder += usize::from(away >= PLATE_FAR);
    }
    (matching as f64 >= opaque as f64 * PLATE_SHARE
        && remainder as f64 >= total as f64 * GLYPH_REMAINDER)
        .then_some(plate)
}

fn percentile(histogram: &[f32; TONE_BINS], total: f32, fraction: f32) -> f32 {
    let mut seen = 0.0;
    for (bin, weight) in histogram.iter().enumerate() {
        seen += weight;
        if seen >= total * fraction {
            return (bin as f32 + 0.5) / TONE_BINS as f32;
        }
    }
    1.0
}

pub(super) fn symbolic(pixels: &Raster) -> Mask {
    let alpha: Vec<f32> = pixels
        .rgba
        .iter()
        .map(|pixel| f32::from(pixel[3]) / 255.0)
        .collect();
    Mask::new(
        pixels,
        &alpha,
        |index| tone_of(pixels.rgba[index]),
        whole(pixels),
    )
}

fn whole(pixels: &Raster) -> Bounds {
    Bounds {
        left: 0,
        top: 0,
        width: pixels.width,
        height: pixels.height,
    }
}

pub(super) fn derived(pixels: &Raster) -> Mask {
    let plate = find_plate(pixels);
    let mut histogram = [0.0f32; TONE_BINS];
    let mut total = 0.0f32;
    let (mut left, mut top, mut right, mut bottom) = (pixels.width, pixels.height, 0, 0);
    let mut seen = false;
    let mut alpha = Vec::with_capacity(pixels.rgba.len());
    let mut tones = Vec::with_capacity(pixels.rgba.len());
    for y in 0..pixels.height {
        for x in 0..pixels.width {
            let pixel = pixels.at(x, y);
            let opacity = f32::from(pixel[3]) / 255.0;
            let covered = plate.map_or(opacity, |plate| {
                opacity
                    * smoothstep(PLATE_NEAR, PLATE_FAR, distance(rgb(pixel), plate))
                    * smoothstep(0.6, 0.95, opacity)
            });
            let tone = tone_of(pixel);
            histogram[((tone * TONE_BINS as f32) as usize).min(TONE_BINS - 1)] += covered;
            total += covered;
            alpha.push(covered);
            tones.push(tone);
            if covered * 255.0 < VISIBLE {
                continue;
            }
            seen = true;
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    if !seen {
        return Mask::new(pixels, &alpha, |_| 1.0, whole(pixels));
    }
    let low = percentile(&histogram, total, 0.05);
    let high = percentile(&histogram, total, 0.95);
    let range = if high - low < TONE_RANGE {
        0.0
    } else {
        high - low
    };
    let bounds = Bounds {
        left,
        top,
        width: right - left + 1,
        height: bottom - top + 1,
    };
    let level = |index: usize| {
        if range > 0.0 {
            ((tones[index] - low) / range).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    Mask::new(pixels, &alpha, level, bounds)
}
