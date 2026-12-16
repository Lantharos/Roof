mod cast;
mod color;
mod glyphs;
mod icons;
mod palette;
mod seeds;
mod service;
mod themes;

use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::thread;

use adler::Image;
use settings::Snapshot;

use color::{Rgb, Tonal, from_hex, to_hex};
use palette::Scheme;
use seeds::{NEUTRAL, accent_color, named_accent, seed_from_color, wallpaper_seeds};
use service::Service;

const SAMPLE_GRID: u32 = 48;
const ACCENT: &str = "/com/lantharos/kestrel/accent";
const ACCENT_COLOR: &str = "/com/lantharos/kestrel/accent-color";
const PURE_BLACK: &str = "/com/lantharos/kestrel/pure-black";
const ICON_STYLE: &str = "/com/lantharos/kestrel/app-icon-style";
const ICON_TINT: &str = "/com/lantharos/kestrel/app-icon-tint";
const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";
const NAMED_ACCENT: &str = "/org/gnome/desktop/interface/accent-color";

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Published {
    accent: String,
    wallpaper_accent: String,
    pure_black: bool,
    light: Scheme,
    dark: Scheme,
    app_icons: HashMap<String, String>,
    wallpaper_chroma: f64,
}

pub(crate) struct Appearance {
    service: Service,
    wallpaper: Option<Tonal>,
    wallpaper_chroma: f64,
    published: Published,
}

impl Appearance {
    pub(crate) fn start() -> zbus::Result<Self> {
        glyphs::follow();
        Ok(Self {
            service: Service::start()?,
            wallpaper: None,
            wallpaper_chroma: 0.0,
            published: Published::default(),
        })
    }

    pub(crate) fn sample(&mut self, image: Option<&Image>) {
        let samples = image.map(samples).unwrap_or_default();
        self.wallpaper_chroma = cast::wallpaper_chroma(&samples, SAMPLE_GRID as usize);
        self.wallpaper = Some(
            wallpaper_seeds(&samples)
                .first()
                .copied()
                .unwrap_or(NEUTRAL),
        );
    }

    pub(crate) fn update(&mut self, settings: &Snapshot) {
        let Some(wallpaper) = self.wallpaper else {
            return;
        };
        let custom = settings
            .text(ACCENT_COLOR)
            .and_then(|hex| from_hex(&hex))
            .map(seed_from_color);
        let seed = match settings.text(ACCENT).as_deref() {
            Some("white") => NEUTRAL,
            Some("custom") => custom.unwrap_or(wallpaper),
            _ => wallpaper,
        };
        let pure_black = settings.flag(PURE_BLACK, false);
        let dark = settings.text(COLOR_SCHEME).as_deref() == Some("prefer-dark");
        let tint = settings
            .text(ICON_TINT)
            .and_then(|hex| from_hex(&hex))
            .map_or(seed, seed_from_color);
        let style = settings
            .text(ICON_STYLE)
            .unwrap_or_else(|| "default".into());
        let published = Published {
            accent: to_hex(accent_color(seed)),
            wallpaper_accent: to_hex(accent_color(wallpaper)),
            pure_black,
            light: palette::scheme(seed, false, false),
            dark: palette::scheme(seed, true, pure_black),
            app_icons: icons::app_icons(&style, tint, dark),
            wallpaper_chroma: self.wallpaper_chroma,
        };
        if published == self.published {
            return;
        }
        if published.accent != self.published.accent {
            name_accent(named_accent(seed));
        }
        self.published = published.clone();
        self.service.publish(published);
    }
}

fn samples(image: &Image) -> Vec<Rgb> {
    let (width, height) = (image.width as usize, image.height as usize);
    let at = |step: u32, size: usize| {
        ((f64::from(step) + 0.5) * size as f64 / f64::from(SAMPLE_GRID)) as usize
    };
    (0..SAMPLE_GRID)
        .flat_map(|row| (0..SAMPLE_GRID).map(move |column| (row, column)))
        .map(|(row, column)| {
            let offset = (at(row, height) * width + at(column, width)) * 4;
            [
                image.pixels[offset],
                image.pixels[offset + 1],
                image.pixels[offset + 2],
            ]
        })
        .collect()
}

fn name_accent(name: &str) {
    let written = Command::new("dconf")
        .args(["write", NAMED_ACCENT, &format!("'{name}'")])
        .stdin(Stdio::null())
        .spawn();
    match written {
        Ok(mut child) => {
            thread::spawn(move || child.wait());
        }
        Err(error) => eprintln!("wallpaper: the accent's name wasn't saved: {error}"),
    }
}
