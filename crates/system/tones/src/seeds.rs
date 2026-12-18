use std::sync::LazyLock;

use crate::color::{Rgb, Tonal, WHITE, from_oklch, hue_distance, hue_of, lab_from_oklch, to_oklch};

const ACCENT_TONE: f64 = 0.72;
const HUE_BINS: usize = 36;
const HUE_WINDOW: f64 = 18.0;
const MIN_LIGHTNESS: f64 = 0.25;
const MIN_CHROMA: f64 = 0.035;
const MIN_VIVID_SHARE: f64 = 0.05;
const MIN_PEAK_SHARE: f64 = 0.12;
const IGNORED_TOP: f64 = 0.4;
pub const CHROMA_FLOOR: f64 = 0.07;
const CHROMA_CEILING: f64 = 0.2;
const WALLPAPER_COLORS: usize = 4;

pub const NEUTRAL: Tonal = Tonal {
    hue: 0.0,
    chroma: 0.0,
};

const NAMED_ACCENTS: [(&str, Rgb); 8] = [
    ("blue", [53, 132, 228]),
    ("teal", [33, 144, 164]),
    ("green", [58, 148, 74]),
    ("yellow", [200, 136, 0]),
    ("orange", [237, 91, 0]),
    ("red", [230, 45, 66]),
    ("pink", [213, 97, 153]),
    ("purple", [145, 65, 172]),
];

#[derive(Clone, Copy)]
struct Sample {
    color: [f64; 3],
    weight: f64,
}

pub fn is_neutral(seed: Tonal) -> bool {
    seed.chroma == 0.0
}

pub fn accent_color(seed: Tonal) -> Rgb {
    if is_neutral(seed) {
        WHITE
    } else {
        from_oklch([ACCENT_TONE, seed.chroma, seed.hue])
    }
}

pub fn seed_from_color(color: Rgb) -> Tonal {
    let [_, chroma, hue] = to_oklch(color);
    Tonal {
        hue,
        chroma: chroma.min(CHROMA_CEILING),
    }
}

static NAMED_ACCENT_HUES: LazyLock<[(&'static str, f64); 8]> =
    LazyLock::new(|| NAMED_ACCENTS.map(|(name, color)| (name, to_oklch(color)[2])));

pub fn named_accent(Tonal { hue, chroma }: Tonal) -> &'static str {
    if chroma < CHROMA_FLOOR / 2.0 {
        return "slate";
    }
    NAMED_ACCENT_HUES
        .iter()
        .map(|(name, accent_hue)| (*name, hue_distance(hue, *accent_hue)))
        .fold(("blue", f64::MAX), |best, (name, distance)| {
            if distance < best.1 {
                (name, distance)
            } else {
                best
            }
        })
        .0
}

pub fn wallpaper_seeds(samples: &[Rgb]) -> Vec<Tonal> {
    let oklch: Vec<[f64; 3]> = samples.iter().map(|rgb| to_oklch(*rgb)).collect();
    let main = seed_from_oklch(&oklch);
    let mut seeds = if is_neutral(main) { vec![] } else { vec![main] };
    let even: Vec<Sample> = oklch
        .iter()
        .map(|&color| Sample { color, weight: 1.0 })
        .collect();
    for seed in seeds_of(&even, WALLPAPER_COLORS) {
        if seeds.len() < WALLPAPER_COLORS
            && seeds
                .iter()
                .all(|kept| hue_distance(kept.hue, seed.hue) > 2.0 * HUE_WINDOW)
        {
            seeds.push(seed);
        }
    }
    seeds
}

fn seed_from_oklch(oklch: &[[f64; 3]]) -> Tonal {
    let rows = (oklch.len() as f64).sqrt().round().max(1.0);
    let columns = (oklch.len() as f64 / rows).round().max(1.0) as usize;
    let weighted: Vec<Sample> = oklch
        .iter()
        .enumerate()
        .map(|(index, &color)| Sample {
            color,
            weight: toward_taskbar((index / columns) as f64, rows),
        })
        .collect();
    seeds_of(&weighted, 1).first().copied().unwrap_or(NEUTRAL)
}

#[cfg(test)]
fn seed_from_samples(samples: &[Rgb]) -> Tonal {
    let oklch: Vec<[f64; 3]> = samples.iter().map(|rgb| to_oklch(*rgb)).collect();
    seed_from_oklch(&oklch)
}

fn toward_taskbar(row: f64, rows: f64) -> f64 {
    let depth = (row + 0.5) / rows;
    ((depth - IGNORED_TOP) / (1.0 - IGNORED_TOP)).max(0.0)
}

fn total_weight(samples: &[Sample]) -> f64 {
    samples.iter().map(|sample| sample.weight).sum()
}

fn seeds_of(samples: &[Sample], count: usize) -> Vec<Tonal> {
    let colors: Vec<Sample> = samples
        .iter()
        .copied()
        .filter(|sample| sample.weight > 0.0 && sample.color[0] >= MIN_LIGHTNESS)
        .collect();
    let vivid: Vec<Sample> = colors
        .iter()
        .copied()
        .filter(|sample| sample.color[1] >= MIN_CHROMA)
        .collect();
    if vivid.is_empty() || total_weight(&vivid) <= total_weight(&colors) * MIN_VIVID_SHARE {
        return Vec::new();
    }
    peak_hues(&vivid, count)
        .into_iter()
        .map(|center| seed_around(&vivid, center))
        .collect()
}

fn hue_scores(samples: &[Sample]) -> [f64; HUE_BINS] {
    let mut scores = [0.0; HUE_BINS];
    for Sample {
        color: [_, chroma, hue],
        weight,
    } in samples
    {
        let bin = (hue / 360.0 * HUE_BINS as f64).floor() as usize % HUE_BINS;
        scores[bin] += chroma * chroma * weight;
    }
    std::array::from_fn(|bin| {
        scores[bin] + 0.5 * (scores[(bin + HUE_BINS - 1) % HUE_BINS] + scores[(bin + 1) % HUE_BINS])
    })
}

fn peak_hues(samples: &[Sample], count: usize) -> Vec<f64> {
    let scores = hue_scores(samples);
    let best = scores.iter().copied().fold(f64::MIN, f64::max);
    let mut bins: Vec<usize> = (0..HUE_BINS).collect();
    bins.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]));
    let mut peaks = Vec::new();
    for bin in bins {
        if peaks.len() == count || scores[bin] < best * MIN_PEAK_SHARE {
            break;
        }
        let hue = (bin as f64 + 0.5) * 360.0 / HUE_BINS as f64;
        if peaks
            .iter()
            .all(|peak| hue_distance(*peak, hue) > 2.0 * HUE_WINDOW)
        {
            peaks.push(hue);
        }
    }
    peaks
}

fn seed_around(vivid: &[Sample], center: f64) -> Tonal {
    let (mut sum_a, mut sum_b, mut sum_chroma, mut sum_weight) = (0.0, 0.0, 0.0, 0.0);
    for sample in vivid {
        if hue_distance(sample.color[2], center) > HUE_WINDOW {
            continue;
        }
        let weight = sample.color[1] * sample.color[1] * sample.weight;
        let [_, a, b] = lab_from_oklch(sample.color);
        sum_a += a * weight;
        sum_b += b * weight;
        sum_chroma += sample.color[1] * weight;
        sum_weight += weight;
    }
    Tonal {
        hue: hue_of(sum_a, sum_b),
        chroma: (sum_chroma / sum_weight).clamp(CHROMA_FLOOR, CHROMA_CEILING),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: usize = 48;
    const SKY: Rgb = [70, 130, 210];
    const ROCK: Rgb = [128, 126, 122];
    const MEADOW: Rgb = [90, 150, 60];
    const SUNSET: Rgb = [235, 120, 50];

    fn from_top(color_at: impl Fn(f64) -> Rgb) -> Vec<Rgb> {
        (0..ROWS * ROWS)
            .map(|index| color_at(((index / ROWS) as f64 + 0.5) / ROWS as f64))
            .collect()
    }

    #[test]
    fn the_accent_follows_the_bottom_of_the_wallpaper() {
        let rock = from_top(|depth| if depth < 0.45 { SKY } else { ROCK });
        assert!(is_neutral(seed_from_samples(&rock)));
        let meadow = from_top(|depth| if depth < 0.5 { SKY } else { MEADOW });
        assert_eq!(named_accent(seed_from_samples(&meadow)), "green");
        let water = from_top(|depth| if depth < 0.5 { SUNSET } else { SKY });
        assert_eq!(named_accent(seed_from_samples(&water)), "blue");
        assert_eq!(
            named_accent(seed_from_samples(&from_top(|_| SUNSET))),
            "orange"
        );
    }
}
