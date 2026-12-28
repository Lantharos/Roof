use super::bake::ICON_SIZE;

const HALF: f32 = ICON_SIZE as f32 / 2.0;
const RADIUS: f32 = ICON_SIZE as f32 * 0.225;
/// How far a corner's curve runs along each side, and the power it follows, as
/// Kestrel and Adler draw corners.
const REACH: f32 = RADIUS * 1.866_666_7;
const POWER: f32 = 4.061_137;

/// A pixel's distance from the outline of the plate, below zero inside it, and
/// the way the nearest side faces.
pub(super) struct Edge {
    pub(super) distance: f32,
    pub(super) outward: [f32; 2],
}

impl Edge {
    pub(super) fn at(pixel: [usize; 2]) -> Self {
        let from = pixel.map(|along| along as f32 + 0.5 - HALF);
        let [right, down] = from.map(f32::signum);
        let [across, along] = from.map(|side| side.abs() - HALF);
        let corner = [across, along].map(|side| (side + REACH) / REACH);
        if corner[0].min(corner[1]) <= 0.0 {
            return Self {
                distance: across.max(along),
                outward: if across > along {
                    [right, 0.0]
                } else {
                    [0.0, down]
                },
            };
        }
        let length = (corner[0].powf(POWER) + corner[1].powf(POWER)).powf(POWER.recip());
        let slope = corner.map(|side| (side / length).powf(POWER - 1.0));
        let steep = slope[0].hypot(slope[1]);
        Self {
            distance: (length - 1.0) * REACH / steep,
            outward: [right * slope[0] / steep, down * slope[1] / steep],
        }
    }

    pub(super) fn cover(&self) -> f32 {
        (0.5 - self.distance).clamp(0.0, 1.0)
    }
}
