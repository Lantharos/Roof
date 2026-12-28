use super::super::glyphs::{GLYPH_SIZE, Raster};
use super::{Paint, glass};

/// Leaves the glyph 64% of the icon, so its pixels are used as they are.
pub(super) const ICON_SIZE: usize = GLYPH_SIZE * 25 / 16;
const INSET: usize = (ICON_SIZE - GLYPH_SIZE) / 2;
pub(super) const CORNER: f32 = 0.225;

/// A colour whose channels are multiplied by its opacity.
#[derive(Clone, Copy)]
pub(super) struct Color([f32; 4]);

impl Color {
    pub(super) fn of([red, green, blue, alpha]: [u8; 4]) -> Self {
        let alpha = f32::from(alpha) / 255.0;
        let [red, green, blue] = [red, green, blue].map(|c| f32::from(c) / 255.0 * alpha);
        Self([red, green, blue, alpha])
    }

    pub(super) fn white(alpha: f32) -> Self {
        Self([alpha; 4])
    }

    pub(super) fn black(alpha: f32) -> Self {
        Self([0.0, 0.0, 0.0, alpha])
    }

    pub(super) fn times(self, cover: f32) -> Self {
        Self(self.0.map(|channel| channel * cover))
    }

    pub(super) fn over(self, below: Self) -> Self {
        let through = 1.0 - self.0[3];
        Self(std::array::from_fn(|channel| {
            self.0[channel] + below.0[channel] * through
        }))
    }

    pub(super) fn towards(self, other: Self, amount: f32) -> Self {
        self.times(1.0 - amount).plus(other.times(amount))
    }

    fn plus(self, other: Self) -> Self {
        Self(std::array::from_fn(|channel| {
            self.0[channel] + other.0[channel]
        }))
    }

    fn straight(self) -> [u8; 4] {
        let [red, green, blue, alpha] = self.0;
        if alpha <= 0.0 {
            return [0; 4];
        }
        [red / alpha, green / alpha, blue / alpha, alpha]
            .map(|channel| (channel * 255.0).round() as u8)
    }
}

/// How far a pixel is outside the plate, below zero inside it.
fn outside(x: usize, y: usize) -> f32 {
    let half = ICON_SIZE as f32 / 2.0;
    let radius = ICON_SIZE as f32 * CORNER;
    let [across, down] = [x, y].map(|at| (at as f32 + 0.5 - half).abs() - half + radius);
    across.max(0.0).hypot(down.max(0.0)) + across.max(down).min(0.0) - radius
}

pub(super) fn cover(outside: f32) -> f32 {
    (0.5 - outside).clamp(0.0, 1.0)
}

pub(super) fn glyph_at(glyph: &Raster, x: usize, y: usize) -> [u8; 4] {
    let inside = INSET..INSET + GLYPH_SIZE;
    if inside.contains(&x) && inside.contains(&y) {
        glyph.rgba[(y - INSET) * GLYPH_SIZE + x - INSET]
    } else {
        [0; 4]
    }
}

pub(super) fn bake(paint: &Paint, glyph: &Raster) -> Vec<u8> {
    let [plate, ink, shade] = [paint.plate, paint.ink, paint.shade].map(Color::of);
    (0..ICON_SIZE * ICON_SIZE)
        .flat_map(|index| {
            let (x, y) = (index % ICON_SIZE, index / ICON_SIZE);
            let [level, _, _, alpha] = glyph_at(glyph, x, y).map(|c| f32::from(c) / 255.0);
            let ink = shade.towards(ink, level);
            let icon = if paint.is_glass() {
                glass::pixel(plate, ink, glyph, [x, y])
            } else {
                ink.times(alpha).over(plate.times(cover(outside(x, y))))
            };
            icon.straight()
        })
        .collect()
}
