const FIXED_ONE: i64 = 1 << 16;
const BOX_ABOVE: f64 = 16.0;
const MAX_SUBSAMPLE: f64 = 128.0;

pub(super) fn fixed_16_16(value: f64) -> i64 {
    (value * 65536.0).round_ties_even() as i64
}

pub(super) struct Transform {
    scale: i64,
    origin: [i64; 2],
    offset: [i64; 2],
    nearest: bool,
}

impl Transform {
    pub(super) fn new(scale: f64, origin: [f64; 2], center: [f64; 2]) -> Self {
        if scale == 1.0 && origin.iter().all(|value| *value == value.floor()) {
            return Self {
                scale: FIXED_ONE,
                origin: [0; 2],
                offset: origin.map(|value| value as i64),
                nearest: true,
            };
        }
        let shift = Self::shift(scale, origin);
        let origin = [0, 1].map(|axis| shift[axis] * scale + origin[axis]);
        let mut transform = Self {
            scale: fixed_16_16(scale),
            origin: origin.map(fixed_16_16),
            offset: shift.map(|value| -value as i64),
            nearest: false,
        };
        if scale != 1.0 {
            transform.align(scale, origin, center);
        }
        transform
    }

    fn shift(scale: f64, origin: [f64; 2]) -> [f64; 2] {
        if origin == [0.0; 2] {
            return [0.0; 2];
        }
        let mut best = origin;
        let mut norm = origin[0].abs().max(origin[1].abs());
        for i in [-1.0, 1.0] {
            for j in [-1.0, 1.0] {
                let determinant: f64 = (scale + i) * (scale + j);
                if determinant.abs() < f64::EPSILON {
                    continue;
                }
                let inverse = 1.0 / determinant;
                let x = -origin[0] * (scale + j) * inverse;
                let y = -origin[1] * (scale + i) * inverse;
                let candidate = x.abs().max(y.abs());
                if norm > candidate {
                    norm = candidate;
                    best = [x, y];
                }
            }
        }
        best.map(f64::floor)
    }

    fn align(&mut self, scale: f64, origin: [f64; 2], center: [f64; 2]) {
        let inverse = 1.0 / scale;
        for _ in 0..5 {
            let error = [0, 1].map(|axis| {
                let mapped = self.map(fixed_16_16(center[axis]), axis) as f64 / 65536.0;
                let back = inverse * mapped + -origin[axis] * inverse;
                fixed_16_16(scale * (back - center[axis]))
            });
            for (origin, error) in self.origin.iter_mut().zip(error) {
                *origin -= error;
            }
            if error == [0, 0] {
                return;
            }
        }
    }

    fn map(&self, position: i64, axis: usize) -> i64 {
        self.scale * (position >> 16)
            + ((self.scale * (position & 0xffff) + 0x8000) >> 16)
            + self.origin[axis]
    }

    pub(super) fn nearest(&self) -> bool {
        self.nearest
    }

    pub(super) fn at(&self, x: usize, y: usize) -> [i64; 2] {
        let center = |pixel: usize, axis: usize| {
            (pixel as i64 + self.offset[axis]) * FIXED_ONE + FIXED_ONE / 2
        };
        if self.nearest {
            return [center(x, 0), center(y, 1)];
        }
        [self.map(center(x, 0), 0), self.map(center(y, 1), 1)]
    }
}

pub(super) struct Filter {
    width: usize,
    phase_bits: u32,
    weights: Vec<i64>,
}

impl Filter {
    pub(super) fn best(scale: f64) -> Self {
        let (radius, kernel): (f64, fn(f64, f64) -> f64) = if scale > BOX_ABOVE {
            (BOX_ABOVE, box_kernel)
        } else if scale < 1.0 / 128.0 {
            (1.0 / 127.0, catmull_rom)
        } else if scale < 0.5 {
            (1.0 / (1.0 / scale - 1.0), catmull_rom)
        } else {
            (scale.max(1.0), catmull_rom)
        };
        let width = if scale > BOX_ABOVE {
            if radius < 1.0 {
                2
            } else {
                (radius + 1.0).ceil() as usize
            }
        } else {
            2.max((radius * 4.0).ceil() as usize)
        };
        let mut phase_bits = 0;
        while radius * f64::from(1u32 << phase_bits) <= MAX_SUBSAMPLE {
            phase_bits += 1;
        }
        let phases = 1usize << phase_bits;
        let mut weights = Vec::with_capacity(phases * width);
        for phase in 0..phases {
            let fraction = (phase as f64 + 0.5) / phases as f64;
            let first = (fraction - width as f64 / 2.0 - 0.5).ceil() - fraction + 0.5;
            let values: Vec<f64> = (0..width)
                .map(|tap| kernel(first + tap as f64, radius))
                .collect();
            let inverse = 1.0 / values.iter().sum::<f64>();
            let mut row: Vec<i64> = values
                .iter()
                .map(|value| ((value * 65536.0) as i32 as f64 * inverse) as i32 as i64)
                .collect();
            let total: i64 = row.iter().sum();
            row[width / 2] += FIXED_ONE - total;
            weights.extend(row);
        }
        Self {
            width,
            phase_bits,
            weights,
        }
    }

    pub(super) fn taps(&self, position: i64) -> (i64, &[i64]) {
        let shift = 16 - self.phase_bits;
        let centered = ((position >> shift) << shift) + ((1 << shift) >> 1);
        let phase = ((centered & 0xffff) >> shift) as usize;
        let half = (((self.width as i64) << 16) - FIXED_ONE) >> 1;
        let first = (centered - 1 - half) >> 16;
        (first, &self.weights[phase * self.width..][..self.width])
    }
}

fn box_kernel(x: f64, radius: f64) -> f64 {
    0.0_f64.max(
        radius
            .min(1.0)
            .min(((radius + 1.0) / 2.0 - x).min((radius + 1.0) / 2.0 + x)),
    )
}

fn catmull_rom(x: f64, radius: f64) -> f64 {
    cubic(x, radius, 0.0, 0.5)
}

fn cubic(x: f64, radius: f64, b: f64, c: f64) -> f64 {
    if radius < 1.0 {
        return cubic(x * 2.0 - 0.5, radius * 2.0, b, c) + cubic(x * 2.0 + 0.5, radius * 2.0, b, c);
    }
    let ax = (x / radius).abs();
    if ax < 1.0 {
        (((12.0 - 9.0 * b - 6.0 * c) * ax + (-18.0 + 12.0 * b + 6.0 * c)) * ax * ax
            + (6.0 - 2.0 * b))
            / 6.0
    } else if ax < 2.0 {
        ((((-b - 6.0 * c) * ax + (6.0 * b + 30.0 * c)) * ax + (-12.0 * b - 48.0 * c)) * ax
            + (8.0 * b + 24.0 * c))
            / 6.0
    } else {
        0.0
    }
}
