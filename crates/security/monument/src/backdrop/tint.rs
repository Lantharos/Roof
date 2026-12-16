const HUE_BINS: usize = 36;
const HUE_WINDOW: f32 = 18.0;
const MIN_LIGHTNESS: f32 = 0.25;
const MIN_CHROMA: f32 = 0.035;
const MIN_VIVID_SHARE: f32 = 0.05;
const CHROMA_FLOOR: f32 = 0.07;
const CHROMA_CEILING: f32 = 0.2;
const CLOCK_CHROMA: f32 = 0.05;
const LIGHT_INK: f32 = 95.0;
const DARK_INK: f32 = 24.0;
const LIGHT_PICTURE: f32 = 62.0;
const SEE_THROUGH: [&str; 2] = ["clear", "rina"];

type Oklch = [f32; 3];

pub(crate) type Sample = [u8; 3];

#[derive(Clone, Hash, PartialEq)]
pub(crate) struct ClockLook {
    pub(crate) chosen: String,
    pub(crate) material: String,
    pub(crate) place: String,
    pub(crate) dark: bool,
}

pub(crate) fn clock_color(look: &ClockLook, samples: &[Sample]) -> String {
    if !look.chosen.is_empty() {
        return look.chosen.clone();
    }
    let colors: Vec<[f32; 3]> = samples
        .iter()
        .map(|sample| sample.map(|channel| f32::from(channel) / 255.0))
        .collect();
    let (hue, chroma) = seed(&colors);
    let tone = if sees_light(look, samples) {
        DARK_INK
    } else {
        LIGHT_INK
    };
    let [red, green, blue] = at_tone(hue, chroma.min(CLOCK_CHROMA), tone);
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn sees_light(look: &ClockLook, samples: &[Sample]) -> bool {
    if SEE_THROUGH.contains(&look.material.as_str()) && !samples.is_empty() {
        clock_tone(samples, &look.place) > LIGHT_PICTURE
    } else {
        !look.dark
    }
}

fn shares(place: &str) -> (f32, f32) {
    let share = |name: &str| match name {
        "middle" | "center" => 0.5,
        "bottom" | "end" => 1.0,
        _ => 0.0,
    };
    let (row, column) = place
        .split_once('-')
        .expect("places name a row and a column");
    (share(column), share(row))
}

fn clock_tone(samples: &[Sample], place: &str) -> f32 {
    let rows = (samples.len() as f32).sqrt().round() as usize;
    let columns = ((samples.len() as f32 / rows as f32).round() as usize).max(1);
    let (across, down) = shares(place);
    let third = |share: f32, count: usize, index: usize| {
        (index * 3 / count).min(2) == (share * 2.0).round() as usize
    };
    let behind: Vec<f32> = samples
        .iter()
        .enumerate()
        .filter(|(index, _)| {
            third(down, rows, index / columns) && third(across, columns, index % columns)
        })
        .map(|(_, &sample)| tone_of(sample))
        .collect();
    behind.iter().sum::<f32>() / behind.len() as f32
}

fn tone_of(sample: Sample) -> f32 {
    let [red, green, blue] = sample.map(|channel| to_linear(f32::from(channel) / 255.0));
    let luminance = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    if luminance > 0.008_856 {
        116.0 * luminance.cbrt() - 16.0
    } else {
        luminance * 903.296_3
    }
}

fn seed(samples: &[[f32; 3]]) -> (f32, f32) {
    let colors: Vec<Oklch> = samples
        .iter()
        .map(|&rgb| to_oklch(rgb))
        .filter(|color| color[0] >= MIN_LIGHTNESS)
        .collect();
    let vivid: Vec<Oklch> = colors
        .iter()
        .copied()
        .filter(|color| color[1] >= MIN_CHROMA)
        .collect();
    if vivid.is_empty() || vivid.len() as f32 <= colors.len() as f32 * MIN_VIVID_SHARE {
        return (0.0, 0.0);
    }
    let center = peak_hue(&vivid);
    let (mut a, mut b, mut chroma, mut weight) = (0.0, 0.0, 0.0, 0.0);
    for &[_, color_chroma, hue] in vivid
        .iter()
        .filter(|color| hue_distance(color[2], center) <= HUE_WINDOW)
    {
        let share = color_chroma * color_chroma;
        let radians = hue.to_radians();
        a += color_chroma * radians.cos() * share;
        b += color_chroma * radians.sin() * share;
        chroma += color_chroma * share;
        weight += share;
    }
    (
        (b.atan2(a).to_degrees() + 360.0) % 360.0,
        (chroma / weight).clamp(CHROMA_FLOOR, CHROMA_CEILING),
    )
}

fn peak_hue(vivid: &[Oklch]) -> f32 {
    let mut scores = [0.0f32; HUE_BINS];
    for &[_, chroma, hue] in vivid {
        scores[(hue / 360.0 * HUE_BINS as f32) as usize % HUE_BINS] += chroma * chroma;
    }
    let smoothed = |bin: usize| {
        scores[bin] + 0.5 * (scores[(bin + HUE_BINS - 1) % HUE_BINS] + scores[(bin + 1) % HUE_BINS])
    };
    let best = (0..HUE_BINS)
        .max_by(|&first, &second| smoothed(first).total_cmp(&smoothed(second)))
        .expect("there are bins");
    (best as f32 + 0.5) * 360.0 / HUE_BINS as f32
}

fn hue_distance(first: f32, second: f32) -> f32 {
    let difference = (first - second).abs() % 360.0;
    difference.min(360.0 - difference)
}

fn to_linear(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(value: f32) -> u8 {
    let value = if value <= 0.003_130_8 {
        12.92 * value
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn to_oklch(rgb: [f32; 3]) -> Oklch {
    let [r, g, b] = rgb.map(to_linear);
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let lightness = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
    let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let b = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    [
        lightness,
        a.hypot(b),
        (b.atan2(a).to_degrees() + 360.0) % 360.0,
    ]
}

fn linear_of([lightness, chroma, hue]: Oklch) -> [f32; 3] {
    let (a, b) = (
        chroma * hue.to_radians().cos(),
        chroma * hue.to_radians().sin(),
    );
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

fn in_gamut(channels: [f32; 3]) -> bool {
    channels
        .iter()
        .all(|&channel| (-1e-4..=1.0 + 1e-4).contains(&channel))
}

fn clamped_linear(lightness: f32, chroma: f32, hue: f32) -> [f32; 3] {
    let mut fitting = chroma;
    if !in_gamut(linear_of([lightness, chroma, hue])) {
        let (mut low, mut high) = (0.0, chroma);
        for _ in 0..20 {
            let middle = (low + high) / 2.0;
            if in_gamut(linear_of([lightness, middle, hue])) {
                low = middle;
            } else {
                high = middle;
            }
        }
        fitting = low;
    }
    linear_of([lightness, fitting, hue]).map(|channel| channel.clamp(0.0, 1.0))
}

fn at_tone(hue: f32, chroma: f32, tone: f32) -> [u8; 3] {
    let luminance = ((tone + 16.0) / 116.0).powi(3);
    let of = |[red, green, blue]: [f32; 3]| 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if of(clamped_linear(middle, chroma, hue)) < luminance {
            low = middle;
        } else {
            high = middle;
        }
    }
    clamped_linear((low + high) / 2.0, chroma, hue).map(from_linear)
}
