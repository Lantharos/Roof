mod cast;
mod glyphs;
mod icons;
mod service;
mod themes;

use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::thread;

use adler::Image;
use settings::Snapshot;

use service::Service;
use tones::GRID;
use tones::color::{Tonal, from_hex, to_hex};
use tones::palette::{self, Scheme};
use tones::seeds::{NEUTRAL, accent_color, named_accent, seed_from_color, wallpaper_seeds};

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
        let samples = image
            .map(|image| tones::samples(image.width, image.height, &image.pixels))
            .unwrap_or_default();
        self.wallpaper_chroma = cast::wallpaper_chroma(&samples, GRID as usize);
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
