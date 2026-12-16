use adler::Image;

const OPAQUE: u8 = 230;
const VISIBLE: f32 = 8.0 / 255.0;
const PLATE_COVERAGE: f32 = 0.4;
const PLATE_SHARE: f32 = 0.3;
const PLATE_SAMPLES: usize = 20;
const PLATE_AGREEMENT: f32 = 0.7;
const PLATE_MATCH: f32 = 0.12;
const PLATE_NEAR: f32 = 0.1;
const PLATE_FAR: f32 = 0.24;
const GLYPH_REMAINDER: f32 = 0.02;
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
    pub(super) coverage: Vec<f32>,
    pub(super) level: Vec<f32>,
    pub(super) bounds: Bounds,
}

struct Pixels {
    width: usize,
    height: usize,
    rgba: Vec<[u8; 4]>,
}

impl Pixels {
    fn of(image: &Image) -> Self {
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
            rgba,
        }
    }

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

fn tone_of(pixel: [u8; 4]) -> f32 {
    let [red, green, blue] = rgb(pixel);
    0.2126 * red + 0.7152 * green + 0.0722 * blue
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

fn edge_samples(pixels: &Pixels) -> Vec<Rgb> {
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

fn find_plate(pixels: &Pixels) -> Option<Rgb> {
    let total = (pixels.width * pixels.height) as f32;
    let opaque = pixels
        .rgba
        .iter()
        .filter(|pixel| pixel[3] >= OPAQUE)
        .count() as f32;
    if opaque < total * PLATE_COVERAGE {
        return None;
    }
    let samples = edge_samples(pixels);
    let agreeing = |candidate: Rgb| {
        samples
            .iter()
            .filter(|other| distance(candidate, **other) <= PLATE_MATCH)
            .count()
    };
    let (best, count) = samples
        .iter()
        .map(|sample| (*sample, agreeing(*sample)))
        .max_by_key(|(_, count)| *count)?;
    if (count as f32) < PLATE_SAMPLES as f32 * PLATE_AGREEMENT {
        return None;
    }
    let mut plate = [0.0; 3];
    for sample in samples
        .iter()
        .filter(|sample| distance(best, **sample) <= PLATE_MATCH)
    {
        for (channel, value) in plate.iter_mut().zip(sample) {
            *channel += value / count as f32;
        }
    }
    let (mut matching, mut remainder) = (0.0, 0.0);
    for pixel in pixels.rgba.iter().filter(|pixel| pixel[3] >= OPAQUE) {
        let away = distance(rgb(*pixel), plate);
        matching += f32::from(u8::from(away <= PLATE_MATCH));
        remainder += f32::from(u8::from(away >= PLATE_FAR));
    }
    (matching >= opaque * PLATE_SHARE && remainder >= total * GLYPH_REMAINDER).then_some(plate)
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

pub(super) fn symbolic(image: &Image) -> Mask {
    let pixels = Pixels::of(image);
    Mask {
        width: pixels.width,
        coverage: pixels
            .rgba
            .iter()
            .map(|pixel| f32::from(pixel[3]) / 255.0)
            .collect(),
        level: pixels.rgba.iter().map(|&pixel| tone_of(pixel)).collect(),
        bounds: Bounds {
            left: 0,
            top: 0,
            width: pixels.width,
            height: pixels.height,
        },
    }
}

pub(super) fn derived(image: &Image) -> Mask {
    let pixels = Pixels::of(image);
    let plate = find_plate(&pixels);
    let mut histogram = [0.0; TONE_BINS];
    let mut total = 0.0;
    let (mut left, mut top, mut right, mut bottom) = (pixels.width, pixels.height, 0, 0);
    let mut seen = false;
    let mut coverage = Vec::with_capacity(pixels.rgba.len());
    let mut tones = Vec::with_capacity(pixels.rgba.len());
    for y in 0..pixels.height {
        for x in 0..pixels.width {
            let pixel = pixels.at(x, y);
            let alpha = f32::from(pixel[3]) / 255.0;
            let covered = plate.map_or(alpha, |plate| {
                alpha
                    * smoothstep(PLATE_NEAR, PLATE_FAR, distance(rgb(pixel), plate))
                    * smoothstep(0.6, 0.95, alpha)
            });
            let tone = tone_of(pixel);
            histogram[((tone * TONE_BINS as f32) as usize).min(TONE_BINS - 1)] += covered;
            total += covered;
            coverage.push(covered);
            tones.push(tone);
            if covered < VISIBLE {
                continue;
            }
            seen = true;
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    let (bounds, low, range) = if seen {
        let low = percentile(&histogram, total, 0.05);
        let high = percentile(&histogram, total, 0.95);
        (
            Bounds {
                left,
                top,
                width: right - left + 1,
                height: bottom - top + 1,
            },
            low,
            if high - low < TONE_RANGE {
                0.0
            } else {
                high - low
            },
        )
    } else {
        (
            Bounds {
                left: 0,
                top: 0,
                width: pixels.width,
                height: pixels.height,
            },
            0.0,
            0.0,
        )
    };
    let level = tones
        .into_iter()
        .map(|tone| {
            if range > 0.0 {
                ((tone - low) / range).clamp(0.0, 1.0)
            } else {
                1.0
            }
        })
        .collect();
    Mask {
        width: pixels.width,
        coverage,
        level,
        bounds,
    }
}
