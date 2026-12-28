use std::f32::consts::FRAC_1_SQRT_2;

use super::super::glyphs::Raster;
use super::bake::{CORNER, Color, ICON_SIZE, cover, glyph_at};

const SIDE: f32 = ICON_SIZE as f32;
const PLATE_BEZEL: f32 = SIDE * 0.12;
const GLYPH_BEZEL: f32 = SIDE * 0.05;
const DROP: f32 = SIDE * 0.04;
const SHADOW: f32 = 0.22;
const GLYPH_TINT: f32 = 0.85;
const PLATE_GLINT: Glint = Glint {
    shine: 0.45,
    width: 0.3,
};
const GLYPH_GLINT: Glint = Glint {
    shine: 0.55,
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

/// The light a bevel catches from the top left, and weaker from across.
struct Glint {
    shine: f32,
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
        Color::white(self.shine * (0.3 + 0.7 * facing.max(-0.6 * facing)) * line * line)
    }
}

/// A pixel of a glass plate with a glass glyph floating just above it.
pub(super) fn pixel(plate: Color, ink: Color, glyph: &Raster, at: [usize; 2]) -> Color {
    let (outside, plate_bevel) = plate_bevel(at);
    let covered = cover(outside);
    if covered == 0.0 {
        return Color::white(0.0);
    }
    let shown = |by| glyph_cover(glyph, at, by);
    let raised = shown([0.0, 0.0]);
    let shadow = (shown([-DROP, -DROP]) + shown([DROP, -DROP])) * 0.5 * SHADOW;
    let below = PLATE_GLINT
        .on(&plate_bevel)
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

fn plate_bevel(at: [usize; 2]) -> (f32, Bevel) {
    let half = SIDE / 2.0;
    let radius = SIDE * CORNER;
    let from = at.map(|along| along as f32 + 0.5 - half);
    let [across, down] = from.map(|along| along.abs() - half + radius);
    let round = across.max(0.0).hypot(down.max(0.0));
    let outside = round + across.max(down).min(0.0) - radius;
    let [right, below] = from.map(f32::signum);
    let outward = if across > 0.0 && down > 0.0 {
        [right * across / round, below * down / round]
    } else if across > down {
        [right, 0.0]
    } else {
        [0.0, below]
    };
    let inside = (-outside / PLATE_BEZEL).clamp(0.0, 1.0);
    (outside, Bevel { outward, inside })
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
