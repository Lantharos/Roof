use std::collections::HashMap;

use super::color::{Rgb, Tonal, at_tone, to_hex};
use super::seeds::is_neutral;

const ERROR_HUE: f64 = 27.0;
const ERROR_CHROMA: f64 = 0.18;
const TERTIARY_ROTATION: f64 = 60.0;
const SURFACE_KNEE: f64 = 0.07;
const SURFACE_CEILING: f64 = 0.085;
const ANSI_HUES: [f64; 6] = [25.0, 145.0, 95.0, 255.0, 330.0, 200.0];
const ANSI_CHROMA: f64 = 0.15;
const HARMONIZE_LIMIT: f64 = 15.0;

#[derive(Clone, Copy)]
enum Tonals {
    Primary,
    Secondary,
    Tertiary,
    Error,
    Neutral,
    NeutralVariant,
}

use Tonals::*;

const ROLES: [(&str, Tonals, f64, f64); 32] = [
    ("primary", Primary, 40.0, 80.0),
    ("onPrimary", Primary, 100.0, 20.0),
    ("primaryContainer", Primary, 90.0, 30.0),
    ("onPrimaryContainer", Primary, 10.0, 90.0),
    ("secondary", Secondary, 40.0, 80.0),
    ("onSecondary", Secondary, 100.0, 20.0),
    ("secondaryContainer", Secondary, 90.0, 30.0),
    ("onSecondaryContainer", Secondary, 10.0, 90.0),
    ("tertiary", Tertiary, 40.0, 80.0),
    ("onTertiary", Tertiary, 100.0, 20.0),
    ("tertiaryContainer", Tertiary, 90.0, 30.0),
    ("onTertiaryContainer", Tertiary, 10.0, 90.0),
    ("error", Error, 40.0, 80.0),
    ("onError", Error, 100.0, 20.0),
    ("errorContainer", Error, 90.0, 30.0),
    ("onErrorContainer", Error, 10.0, 90.0),
    ("surface", Neutral, 98.0, 6.0),
    ("surfaceDim", Neutral, 87.0, 6.0),
    ("surfaceBright", Neutral, 98.0, 24.0),
    ("surfaceContainerLowest", Neutral, 100.0, 4.0),
    ("surfaceContainerLow", Neutral, 96.0, 10.0),
    ("surfaceContainer", Neutral, 94.0, 12.0),
    ("surfaceContainerHigh", Neutral, 92.0, 17.0),
    ("surfaceContainerHighest", Neutral, 90.0, 22.0),
    ("onSurface", Neutral, 10.0, 90.0),
    ("surfaceVariant", NeutralVariant, 90.0, 30.0),
    ("onSurfaceVariant", NeutralVariant, 30.0, 80.0),
    ("outline", NeutralVariant, 50.0, 60.0),
    ("outlineVariant", NeutralVariant, 80.0, 30.0),
    ("inverseSurface", Neutral, 20.0, 90.0),
    ("inverseOnSurface", Neutral, 95.0, 20.0),
    ("inversePrimary", Primary, 80.0, 40.0),
];

const PURE_BLACK_TONES: [(&str, f64); 8] = [
    ("surface", 0.0),
    ("surfaceDim", 0.0),
    ("surfaceBright", 18.0),
    ("surfaceContainerLowest", 0.0),
    ("surfaceContainerLow", 4.0),
    ("surfaceContainer", 8.0),
    ("surfaceContainerHigh", 12.0),
    ("surfaceContainerHighest", 17.0),
];

const MONOCHROME_TONES: [(&str, f64, f64); 5] = [
    ("primary", 10.0, 100.0),
    ("onPrimary", 100.0, 10.0),
    ("primaryContainer", 25.0, 85.0),
    ("onPrimaryContainer", 100.0, 0.0),
    ("inversePrimary", 100.0, 10.0),
];

pub(crate) type Colors = HashMap<String, String>;

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Scheme {
    pub(crate) colors: Colors,
    pub(crate) terminal: Colors,
}

struct Palettes {
    seed: Tonal,
    surface_chroma: f64,
}

impl Palettes {
    fn new(seed: Tonal) -> Self {
        Self {
            seed,
            surface_chroma: soft_knee(seed.chroma, SURFACE_KNEE, SURFACE_CEILING),
        }
    }

    fn tonal(&self, which: Tonals) -> Tonal {
        let Tonal { hue, chroma } = self.seed;
        match which {
            Primary => self.seed,
            Secondary => Tonal {
                hue,
                chroma: chroma * 0.35,
            },
            Tertiary => Tonal {
                hue: (hue + TERTIARY_ROTATION) % 360.0,
                chroma: chroma * 0.7,
            },
            Error => Tonal {
                hue: ERROR_HUE,
                chroma: ERROR_CHROMA,
            },
            Neutral => Tonal {
                hue,
                chroma: self.surface_chroma * 0.12,
            },
            NeutralVariant => Tonal {
                hue,
                chroma: self.surface_chroma * 0.2,
            },
        }
    }
}

fn soft_knee(value: f64, knee: f64, ceiling: f64) -> f64 {
    if value <= knee {
        return value;
    }
    let room = ceiling - knee;
    knee + room * (1.0 - ((knee - value) / room).exp())
}

pub(crate) fn scheme(seed: Tonal, dark: bool, pure_black: bool) -> Scheme {
    let palettes = Palettes::new(seed);
    let monochrome = is_neutral(seed);
    let colors: HashMap<&str, Rgb> = ROLES
        .iter()
        .map(|&(role, which, light, dark_tone)| {
            let (light, dark_tone) = MONOCHROME_TONES
                .iter()
                .find(|(name, ..)| monochrome && *name == role)
                .map_or((light, dark_tone), |&(_, light, dark)| (light, dark));
            let black = PURE_BLACK_TONES
                .iter()
                .find(|(name, _)| pure_black && *name == role)
                .map(|(_, tone)| *tone);
            let tone = if dark {
                black.unwrap_or(dark_tone)
            } else {
                light
            };
            (role, at_tone(palettes.tonal(which), tone))
        })
        .collect();
    let terminal = terminal(&colors, &palettes, dark);
    let hex = |entries: Vec<(String, Rgb)>| {
        entries
            .into_iter()
            .map(|(key, color)| (key, to_hex(color)))
            .collect()
    };
    Scheme {
        colors: hex(colors
            .iter()
            .map(|(role, color)| (role.to_string(), *color))
            .collect()),
        terminal: hex(terminal),
    }
}

fn harmonize(hue: f64, towards: f64) -> f64 {
    let difference = ((towards - hue + 540.0) % 360.0) - 180.0;
    (hue + difference.signum() * (difference.abs() / 2.0).min(HARMONIZE_LIMIT) + 360.0) % 360.0
}

fn terminal(colors: &HashMap<&str, Rgb>, palettes: &Palettes, dark: bool) -> Vec<(String, Rgb)> {
    let [normal, bright, black, bright_black, white, bright_white] = if dark {
        [70.0, 80.0, 20.0, 55.0, 80.0, 95.0]
    } else {
        [40.0, 46.0, 20.0, 45.0, 75.0, 90.0]
    };
    let seed = palettes.seed;
    let hues = ANSI_HUES.map(|hue| {
        if is_neutral(seed) {
            hue
        } else {
            harmonize(hue, seed.hue)
        }
    });
    let ansi_at = |tone: f64| {
        hues.map(|hue| {
            at_tone(
                Tonal {
                    hue,
                    chroma: ANSI_CHROMA,
                },
                tone,
            )
        })
    };
    let (neutral, variant) = (palettes.tonal(Neutral), palettes.tonal(NeutralVariant));
    let ansi = std::iter::once(at_tone(neutral, black))
        .chain(ansi_at(normal))
        .chain([at_tone(variant, white), at_tone(variant, bright_black)])
        .chain(ansi_at(bright))
        .chain([at_tone(neutral, bright_white)]);
    let role = |name: &str| colors[name];
    [
        ("foreground", role("onSurface")),
        ("background", role("surface")),
        ("cursor", role("primary")),
        ("cursorText", role("onPrimary")),
        ("selectionBackground", role("primaryContainer")),
        ("selectionForeground", role("onPrimaryContainer")),
    ]
    .into_iter()
    .map(|(name, color)| (name.to_owned(), color))
    .chain(
        ansi.enumerate()
            .map(|(index, color)| (format!("color{index}"), color)),
    )
    .collect()
}
