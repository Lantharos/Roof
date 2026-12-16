use super::mask::Mask;
use super::sampling::{Filter, Transform};

const FIXED_ONE: i64 = 256;

pub(super) fn place(mask: &Mask, glyph_box: f64, size: usize) -> Vec<u8> {
    let bounds = &mask.bounds;
    let scale = glyph_box / bounds.width.max(bounds.height) as f64;
    let left = (size as f64 - bounds.width as f64 * scale) / 2.0;
    let top = (size as f64 - bounds.height as f64 * scale) / 2.0;
    let columns = Span::new(left, bounds.width as f64 * scale, size);
    let rows = Span::new(top, bounds.height as f64 * scale, size);
    let inverse = 1.0 / scale;
    let sampler = Sampler {
        mask,
        transform: Transform::new(
            inverse,
            [
                -left * inverse + bounds.left as f64,
                -top * inverse + bounds.top as f64,
            ],
            [columns.center(), rows.center()],
        ),
        filter: Filter::best(inverse),
    };
    let mut rgba = vec![0u8; size * size * 4];
    for y in rows.first()..rows.last() {
        let row_cover = rows.cover(y, FIXED_ONE);
        for x in columns.first()..columns.last() {
            let cover = columns.cover(x, row_cover) as u8;
            let [coverage, grey] = sampler.sample(x, y).map(|channel| multiply(channel, cover));
            let at = (y * size + x) * 4;
            rgba[at..at + 4].copy_from_slice(&colorize(coverage, grey));
        }
    }
    rgba
}

struct Span {
    start: i64,
    end: i64,
}

impl Span {
    fn new(start: f64, length: f64, size: usize) -> Self {
        let fixed = |value: f64| (value * FIXED_ONE as f64).round_ties_even() as i64;
        let limit = size as i64 * FIXED_ONE;
        let start_fixed = fixed(start);
        Self {
            start: start_fixed.clamp(0, limit),
            end: (start_fixed + fixed(length)).clamp(0, limit),
        }
    }

    fn first(&self) -> usize {
        (self.start / FIXED_ONE) as usize
    }

    fn last(&self) -> usize {
        ((self.end + FIXED_ONE - 1) / FIXED_ONE) as usize
    }

    fn center(&self) -> f64 {
        self.first() as f64 + (self.last() - self.first()) as f64 / 2.0
    }

    fn cover(&self, cell: usize, full: i64) -> i64 {
        let cell = cell as i64;
        let (first, last) = (self.start / FIXED_ONE, self.end / FIXED_ONE);
        let (start_fraction, end_fraction) = (self.start % FIXED_ONE, self.end % FIXED_ONE);
        if first == last {
            return (full * (self.end - self.start)) >> 8;
        }
        if cell == first && start_fraction != 0 {
            (full * (FIXED_ONE - start_fraction)) >> 8
        } else if cell == last {
            (full * end_fraction) >> 8
        } else if full == FIXED_ONE {
            FIXED_ONE - 1
        } else {
            full - (full >> 8)
        }
    }
}

struct Sampler<'a> {
    mask: &'a Mask,
    transform: Transform,
    filter: Filter,
}

impl Sampler<'_> {
    fn sample(&self, x: usize, y: usize) -> [u8; 2] {
        let [column, row] = self.transform.at(x, y);
        if self.transform.nearest() {
            return self.texel(column >> 16, row >> 16).unwrap_or([0, 0]);
        }
        let (first_column, column_weights) = self.filter.taps(column);
        let (first_row, row_weights) = self.filter.taps(row);
        let (mut coverage, mut grey) = (0i64, 0i64);
        for (row_offset, row_weight) in row_weights.iter().enumerate() {
            for (column_offset, column_weight) in column_weights.iter().enumerate() {
                let Some(texel) = self.texel(
                    first_column + column_offset as i64,
                    first_row + row_offset as i64,
                ) else {
                    continue;
                };
                let weight = (column_weight * row_weight + 0x8000) >> 16;
                coverage += i64::from(texel[0]) * weight;
                grey += i64::from(texel[1]) * weight;
            }
        }
        [coverage, grey].map(|sum| ((sum + 0x8000) >> 16).clamp(0, 255) as u8)
    }

    fn texel(&self, x: i64, y: i64) -> Option<[u8; 2]> {
        let inside =
            (0..self.mask.width as i64).contains(&x) && (0..self.mask.height as i64).contains(&y);
        inside.then(|| {
            let index = y as usize * self.mask.width + x as usize;
            [self.mask.coverage[index], self.mask.grey[index]]
        })
    }
}

fn multiply(channel: u8, cover: u8) -> u8 {
    let product = u32::from(channel) * u32::from(cover) + 0x80;
    ((product + (product >> 8)) >> 8) as u8
}

fn colorize(coverage: u8, grey: u8) -> [u8; 4] {
    if coverage == 0 {
        return [0; 4];
    }
    let level = (f32::from(grey) / f32::from(coverage)).min(1.0);
    let alpha = f32::from(coverage) / 255.0;
    let premultiplied = u32::from((255.0 * level * alpha).round() as u8);
    let opacity = u32::from((alpha * 255.0).round() as u8);
    let straight = ((premultiplied * 255 + opacity / 2) / opacity).min(255) as u8;
    [straight, straight, straight, opacity as u8]
}
