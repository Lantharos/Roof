pub(crate) type Rgb = [u8; 3];
type Lab = [f64; 3];

pub(crate) const WHITE: Rgb = [255, 255, 255];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tonal {
    pub(crate) hue: f64,
    pub(crate) chroma: f64,
}

fn to_linear(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(value: f64) -> u8 {
    let encoded = if value <= 0.003_130_8 {
        12.92 * value
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (255.0 * encoded).round().clamp(0.0, 255.0) as u8
}

fn to_oklab([red, green, blue]: Rgb) -> Lab {
    let (r, g, b) = (to_linear(red), to_linear(green), to_linear(blue));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
}

fn linear_from_oklab([lightness, a, b]: Lab) -> [f64; 3] {
    let l = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (lightness - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
    ]
}

pub(crate) fn hue_of(a: f64, b: f64) -> f64 {
    (b.atan2(a).to_degrees() + 360.0) % 360.0
}

pub(crate) fn to_oklch(color: Rgb) -> Lab {
    let [lightness, a, b] = to_oklab(color);
    [lightness, a.hypot(b), hue_of(a, b)]
}

pub(crate) fn lab_from_oklch([lightness, chroma, hue]: Lab) -> Lab {
    let radians = hue.to_radians();
    [lightness, chroma * radians.cos(), chroma * radians.sin()]
}

fn oklch_to_linear(color: Lab) -> [f64; 3] {
    linear_from_oklab(lab_from_oklch(color))
}

fn in_gamut(channels: [f64; 3]) -> bool {
    channels
        .iter()
        .all(|channel| (-1e-4..=1.0 + 1e-4).contains(channel))
}

fn gamut_chroma(lightness: f64, chroma: f64, hue: f64) -> f64 {
    if in_gamut(oklch_to_linear([lightness, chroma, hue])) {
        return chroma;
    }
    let (mut low, mut high) = (0.0, chroma);
    for _ in 0..20 {
        let middle = (low + high) / 2.0;
        if in_gamut(oklch_to_linear([lightness, middle, hue])) {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

fn clamped_linear(lightness: f64, chroma: f64, hue: f64) -> [f64; 3] {
    oklch_to_linear([lightness, gamut_chroma(lightness, chroma, hue), hue])
        .map(|channel| channel.clamp(0.0, 1.0))
}

fn linear_luminance([red, green, blue]: [f64; 3]) -> f64 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

pub(crate) fn from_oklch([lightness, chroma, hue]: Lab) -> Rgb {
    clamped_linear(lightness, chroma, hue).map(from_linear)
}

fn with_luminance(hue: f64, chroma: f64, luminance: f64) -> Rgb {
    if luminance <= 0.0 {
        return [0, 0, 0];
    }
    if luminance >= 1.0 {
        return WHITE;
    }
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if linear_luminance(clamped_linear(middle, chroma, hue)) < luminance {
            low = middle;
        } else {
            high = middle;
        }
    }
    from_oklch([(low + high) / 2.0, chroma, hue])
}

fn luminance_of_tone(tone: f64) -> f64 {
    if tone > 8.0 {
        ((tone + 16.0) / 116.0).powi(3)
    } else {
        tone / 903.296_296_296_3
    }
}

pub(crate) fn at_tone(Tonal { hue, chroma }: Tonal, tone: f64) -> Rgb {
    with_luminance(hue, chroma, luminance_of_tone(tone))
}

pub(crate) fn hue_distance(first: f64, second: f64) -> f64 {
    let difference = (first - second).abs() % 360.0;
    difference.min(360.0 - difference)
}

pub(crate) fn to_hex([red, green, blue]: Rgb) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

pub(crate) fn from_hex(hex: &str) -> Option<Rgb> {
    let digits = hex.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    let channel = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}
