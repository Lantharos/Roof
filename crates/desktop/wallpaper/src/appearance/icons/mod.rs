mod bake;
mod glass;
mod plate;
mod wardrobe;

use std::collections::HashMap;

use tones::color::{Tonal, at_tone};

pub(super) use wardrobe::{Order, follow};

const PLATE_CHROMA: f64 = 0.05;
const INK_CHROMA: f64 = 0.012;
const CLEAR_RIM: f64 = 0.45;
const WHITE: [u8; 3] = [0xff; 3];
const NEAR_BLACK: [u8; 3] = [0x1b, 0x1b, 0x1f];
const LIGHT: [u8; 3] = [0xf3, 0xf3, 0xef];
const DEEP: [u8; 3] = [0x18, 0x18, 0x17];
const GREY: [u8; 3] = [0x8f, 0x8f, 0x88];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Paint {
    plate: [u8; 4],
    ink: [u8; 4],
    shade: [u8; 4],
    rim: f64,
}

impl Paint {
    fn is_glass(&self) -> bool {
        self.rim > 0.0
    }
}

pub(super) type Styles = [(&'static str, Paint); 3];

fn with_alpha([red, green, blue]: [u8; 3], alpha: f64) -> [u8; 4] {
    [red, green, blue, (alpha * 255.0).round() as u8]
}

fn opaque(color: [u8; 3]) -> [u8; 4] {
    with_alpha(color, 1.0)
}

fn hex(color: [u8; 4]) -> String {
    let [red, green, blue, alpha] = color;
    format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}")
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
        ((WHITE, 0.12), (WHITE, 0.94), (WHITE, 0.5))
    } else {
        ((WHITE, 0.45), (NEAR_BLACK, 0.88), (NEAR_BLACK, 0.45))
    };
    let [plate, ink, shade] = [plate, ink, shade].map(|(color, alpha)| with_alpha(color, alpha));
    Paint {
        plate,
        ink,
        shade,
        rim: CLEAR_RIM,
    }
}

fn monochrome(dark: bool) -> Paint {
    let (plate, ink) = if dark { (DEEP, LIGHT) } else { (LIGHT, DEEP) };
    Paint {
        plate: opaque(plate),
        ink: opaque(ink),
        shade: opaque(GREY),
        rim: 0.0,
    }
}

pub(super) fn styles(seed: Tonal, dark: bool) -> Styles {
    [
        ("tinted", tinted(seed, dark)),
        ("clear", clear(dark)),
        ("monochrome", monochrome(dark)),
    ]
}

pub(super) fn published(style: &str, styles: &Styles) -> HashMap<String, String> {
    let mut icons = HashMap::from([
        ("style".to_owned(), style.to_owned()),
        (
            "glyphs".to_owned(),
            super::glyphs::directory().display().to_string(),
        ),
    ]);
    for (name, paint) in styles {
        icons.insert(format!("{name}-plate"), hex(paint.plate));
        icons.insert(format!("{name}-ink"), hex(paint.ink));
        icons.insert(format!("{name}-shade"), hex(paint.shade));
        icons.insert(format!("{name}-rim"), paint.rim.to_string());
    }
    icons
}
