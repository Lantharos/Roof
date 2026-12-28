mod cast;
mod files;
mod glyphs;
mod icons;
mod service;

use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;

use settings::Snapshot;

use files::{Files, Look};
use icons::Order;
use service::Service;
use tones::GRID;
use tones::color::{Rgb, Tonal, from_hex, to_hex};
use tones::palette::{self, Scheme};
use tones::seeds::{NEUTRAL, accent_color, named_accent, seed_from_color, wallpaper_seeds};

const ACCENT: &str = "/com/lantharos/luft/accent";
const ACCENT_COLOR: &str = "/com/lantharos/luft/accent-color";
const PURE_BLACK: &str = "/com/lantharos/luft/pure-black";
const THEME_APPS: &str = "/com/lantharos/luft/theme-apps";
const ICON_STYLE: &str = "/com/lantharos/luft/app-icon-style";
const ICON_TINT: &str = "/com/lantharos/luft/app-icon-tint";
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
    files: Files,
    icons: Sender<Order>,
    wallpaper: Option<Tonal>,
    wallpaper_chroma: f64,
    published: Published,
}

impl Appearance {
    pub(crate) fn start() -> zbus::Result<Self> {
        let icons = icons::follow();
        glyphs::follow(icons.clone());
        Ok(Self {
            service: Service::start()?,
            files: Files::follow()?,
            icons,
            wallpaper: None,
            wallpaper_chroma: 0.0,
            published: Published::default(),
        })
    }

    pub(crate) fn sample(&mut self, samples: &[Rgb]) {
        self.wallpaper_chroma = cast::wallpaper_chroma(samples, GRID as usize);
        self.wallpaper = Some(wallpaper_seeds(samples).first().copied().unwrap_or(NEUTRAL));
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
        let styles = icons::styles(tint, dark);
        let published = Published {
            accent: to_hex(accent_color(seed)),
            wallpaper_accent: to_hex(accent_color(wallpaper)),
            pure_black,
            light: palette::scheme(seed, false, false),
            dark: palette::scheme(seed, true, pure_black),
            app_icons: icons::published(&style, &styles),
            wallpaper_chroma: self.wallpaper_chroma,
        };
        let name = named_accent(seed);
        self.files.show(Look {
            accent: published.accent.clone(),
            accent_name: name,
            dark,
            pure_black,
            light_scheme: published.light.clone(),
            dark_scheme: published.dark.clone(),
            theme_apps: settings.flag(THEME_APPS, false),
        });
        if published == self.published {
            return;
        }
        if published.accent != self.published.accent {
            name_accent(name);
        }
        if published.app_icons != self.published.app_icons {
            let paint = styles
                .iter()
                .find(|(name, _)| *name == style)
                .map(|(_, paint)| *paint);
            self.icons
                .send(Order::Wear(paint))
                .expect("the icons are drawn as long");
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
