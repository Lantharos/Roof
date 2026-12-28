use std::f32::consts::FRAC_1_SQRT_2;

use super::super::glyphs::Raster;
use super::bake::{Color, ICON_SIZE, glyph_at};
use super::plate::Edge;

const SIDE: f32 = ICON_SIZE as f32;
const PLATE_BEZEL: f32 = SIDE * 0.12;
const GLYPH_BEZEL: f32 = SIDE * 0.05;
const DROP: f32 = SIDE * 0.04;
const SHADOW: f32 = 0.22;
const GLYPH_TINT: f32 = 0.85;
const PLATE_GLINT: Glint = Glint {
    shine: 0.45,
    around: 0.7,
    width: 0.3,
};
const GLYPH_GLINT: Glint = Glint {
    shine: 0.55,
    around: 0.3,
    width: 0.6,
};
const AROUND: [[f32; 2]; 8] = [
    [1.0, 0.0],
    [-1.0, 0.0],
    [0.0, 1.0],
    [0.0, -1.0],
    [FRAC_1_SQRT_2, FRAC_1_SQRT_2],
    [-FRAC_1_SQRT_2, -FRAC_1_SQRT_2],
    [FRAC_1_SQRT_2, -FRAC_1_SQRT_2],
    [-FRAC_1_SQRT_2, FRAC_1_SQRT_2],
];

/// The light a bevel catches: some all around, and more from the top left and
/// from across.
struct Glint {
    shine: f32,
    around: f32,
    width: f32,
}

/// Where a pixel is on a bevel: which way it faces, and how far it is from the
/// outer edge, where 1 is past the bevel.
struct Bevel {
    outward: [f32; 2],
    inside: f32,
}

impl Glint {
    fn on(&self, bevel: &Bevel) -> Color {
        let along = (bevel.inside / self.width).min(1.0);
        let line = 1.0 - along * along * (3.0 - 2.0 * along);
        let facing = -(bevel.outward[0] + bevel.outward[1]) * FRAC_1_SQRT_2;
        let light = self.around + (1.0 - self.around) * facing.max(-0.6 * facing);
        Color::white(self.shine * light * line * line)
    }
}

/// A pixel of a glass plate with a glass glyph floating just above it.
pub(super) fn pixel(plate: Color, ink: Color, glyph: &Raster, at: [usize; 2]) -> Color {
    let edge = Edge::at(at);
    let covered = edge.cover();
    if covered == 0.0 {
        return Color::white(0.0);
    }
    let shown = |by| glyph_cover(glyph, at, by);
    let raised = shown([0.0, 0.0]);
    let shadow = (shown([-DROP, -DROP]) + shown([DROP, -DROP])) * 0.5 * SHADOW;
    let below = PLATE_GLINT
        .on(&Bevel {
            outward: edge.outward,
            inside: (-edge.distance / PLATE_BEZEL).clamp(0.0, 1.0),
        })
        .over(Color::black(shadow))
        .over(plate)
        .times(covered);
    if raised == 0.0 {
        return below;
    }
    let above = GLYPH_GLINT
        .on(&glyph_bevel(shown))
        .over(ink.times(GLYPH_TINT));
    below.towards(above, raised)
}

fn glyph_bevel(shown: impl Fn([f32; 2]) -> f32) -> Bevel {
    let mut inward = [0.0; 2];
    let mut around = 0.0;
    for [x, y] in AROUND {
        let cover = shown([x * GLYPH_BEZEL, y * GLYPH_BEZEL]);
        inward[0] += x * cover;
        inward[1] += y * cover;
        around += cover;
    }
    let steep = inward[0].hypot(inward[1]);
    let outward = if steep > 0.001 {
        inward.map(|along| -along / steep)
    } else {
        [0.0; 2]
    };
    Bevel {
        outward,
        inside: (around * 0.25 - 1.0).clamp(0.0, 1.0),
    }
}

fn glyph_cover(glyph: &Raster, at: [usize; 2], by: [f32; 2]) -> f32 {
    let [x, y] = [0, 1].map(|axis| (at[axis] as f32 + by[axis]).round().max(0.0) as usize);
    f32::from(glyph_at(glyph, x, y)[3]) / 255.0
}
