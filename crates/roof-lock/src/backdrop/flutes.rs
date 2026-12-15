use super::frost::Pixels;

const WIDTH: f32 = 27.0;
const DARK_TONE: (f32, f32) = (0.12, 0.30);
const LIGHT_TONE: (f32, f32) = (0.72, 0.22);

pub(crate) fn fluted(pixels: &Pixels, dark: bool) -> Vec<[f32; 3]> {
    let (base, slope) = if dark { DARK_TONE } else { LIGHT_TONE };
    let row = |y: usize| &pixels.rgb[y * pixels.width..][..pixels.width];
    let mut out = Vec::with_capacity(pixels.rgb.len());
    for y in 0..pixels.height {
        let line = row(y);
        let at = |x: f32| line[(x.round().max(0.0) as usize).min(line.len() - 1)];
        for x in 0..pixels.width {
            let x = x as f32 + 0.5;
            let t = (x / WIDTH).fract() * 2.0 - 1.0;
            let center = x - t * 0.5 * WIDTH;
            let bent = x - (2.4 * bend(t) + t) * 0.5 * WIDTH;
            let spread = 0.06 * t * t * t * WIDTH;
            let color = [at(bent + spread)[0], at(bent)[1], at(bent - spread)[2]];
            let reach = sub(at(center + 1.7 * WIDTH), at(center - 1.7 * WIDTH));
            let depth = mix(0.15, 1.0, smoothstep(0.02, 0.2, length(reach)));
            let l = lum(color);
            let toned = set_lum(color.map(|channel| mix(l, channel, 0.85)), base + slope * l);
            out.push(shine(toned, t, depth, l));
        }
    }
    out
}

fn shine(color: [f32; 3], t: f32, depth: f32, l: f32) -> [f32; 3] {
    let normal = t / (1.0 - 0.9 * t * t).max(0.1).sqrt();
    let crest = (t + 0.3) / 0.16;
    let glint = mix(0.4, 1.0, depth) * (-crest * crest).exp() * (0.03 + 0.09 * l);
    let edge = t * t;
    let seam = edge.powi(4);
    let shade = depth * (0.02 * normal.clamp(-2.0, 2.0) + 0.05 * edge * edge) + 0.04 * seam;
    let lit = color.map(|channel| mix(channel, 1.0, glint));
    let dim = shade * lum(lit).max(0.3);
    lit.map(|channel| (channel - dim).clamp(0.0, 1.0))
}

fn bend(t: f32) -> f32 {
    t / (1.0 - 0.75 * t * t).sqrt() * 0.5
}

fn lum([red, green, blue]: [f32; 3]) -> f32 {
    0.3 * red + 0.59 * green + 0.11 * blue
}

fn set_lum(color: [f32; 3], target: f32) -> [f32; 3] {
    let shift = target - lum(color);
    let mut color = color.map(|channel| channel + shift);
    let low = color.iter().copied().fold(f32::INFINITY, f32::min);
    let high = color.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if low < 0.0 {
        color = color.map(|channel| target + (channel - target) * target / (target - low));
    }
    if high > 1.0 {
        color = color.map(|channel| target + (channel - target) * (1.0 - target) / (high - target));
    }
    color
}

fn sub(first: [f32; 3], second: [f32; 3]) -> [f32; 3] {
    [
        first[0] - second[0],
        first[1] - second[1],
        first[2] - second[2],
    ]
}

fn length(vector: [f32; 3]) -> f32 {
    vector.iter().map(|value| value * value).sum::<f32>().sqrt()
}

fn mix(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
