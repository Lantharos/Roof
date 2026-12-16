use std::collections::HashMap;

use tones::color::{Tonal, at_tone, to_hex};

const PLATE_CHROMA: f64 = 0.05;
const INK_CHROMA: f64 = 0.012;
const CLEAR_RIM: f64 = 0.45;

struct Paint {
    plate: String,
    ink: String,
    shade: String,
    rim: f64,
}

fn with_alpha(hex: &str, alpha: f64) -> String {
    format!("{}{:02x}", &hex[..7], (alpha * 255.0).round() as u8)
}

fn opaque(color: [u8; 3]) -> String {
    with_alpha(&to_hex(color), 1.0)
}

fn tinted(Tonal { hue, chroma }: Tonal, dark: bool) -> Paint {
    let plate = Tonal {
        hue,
        chroma: PLATE_CHROMA.min(chroma * 0.4),
    };
    let ink = Tonal {
        hue,
        chroma: INK_CHROMA.min(chroma * 0.1),
    };
    let [plate_tone, ink_tone, shade_tone] = if dark {
        [12.0, 95.0, 66.0]
    } else {
        [91.0, 16.0, 50.0]
    };
    Paint {
        plate: opaque(at_tone(plate, plate_tone)),
        ink: opaque(at_tone(ink, ink_tone)),
        shade: opaque(at_tone(Tonal { hue, chroma }, shade_tone)),
        rim: 0.0,
    }
}

fn clear(dark: bool) -> Paint {
    let (plate, ink, shade) = if dark {
        (
            with_alpha("#ffffff", 0.12),
            with_alpha("#ffffff", 0.94),
            with_alpha("#ffffff", 0.5),
        )
    } else {
        (
            with_alpha("#ffffff", 0.45),
            with_alpha("#1b1b1f", 0.88),
            with_alpha("#1b1b1f", 0.45),
        )
    };
    Paint {
        plate,
        ink,
        shade,
        rim: CLEAR_RIM,
    }
}

fn monochrome(dark: bool) -> Paint {
    let (light, deep) = ("#f3f3efff".to_owned(), "#181817ff".to_owned());
    let (plate, ink) = if dark { (deep, light) } else { (light, deep) };
    Paint {
        plate,
        ink,
        shade: "#8f8f88ff".into(),
        rim: 0.0,
    }
}

pub(crate) fn app_icons(style: &str, seed: Tonal, dark: bool) -> HashMap<String, String> {
    let mut icons = HashMap::from([
        ("style".to_owned(), style.to_owned()),
        (
            "glyphs".to_owned(),
            super::glyphs::directory().display().to_string(),
        ),
    ]);
    for (name, paint) in [
        ("tinted", tinted(seed, dark)),
        ("clear", clear(dark)),
        ("monochrome", monochrome(dark)),
    ] {
        icons.insert(format!("{name}-plate"), paint.plate);
        icons.insert(format!("{name}-ink"), paint.ink);
        icons.insert(format!("{name}-shade"), paint.shade);
        icons.insert(format!("{name}-rim"), paint.rim.to_string());
    }
    icons
}
