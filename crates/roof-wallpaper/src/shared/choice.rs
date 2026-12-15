use roof_settings::Snapshot;

pub const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";
pub const PICTURE_OPTIONS: &str = "/org/gnome/desktop/background/picture-options";
pub const LIVE_ON_BATTERY: &str = "/com/lantharos/kestrel/live-wallpaper-on-battery";
const CENTER: (f64, f64) = (0.5, 0.5);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mode {
    Light,
    Dark,
}

impl Mode {
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    pub fn current(snapshot: &Snapshot) -> Self {
        match snapshot.text(COLOR_SCHEME).as_deref() {
            Some("prefer-dark") => Self::Dark,
            _ => Self::Light,
        }
    }

    pub fn picture_key(self) -> &'static str {
        match self {
            Self::Light => "/org/gnome/desktop/background/picture-uri",
            Self::Dark => "/org/gnome/desktop/background/picture-uri-dark",
        }
    }

    pub fn live_key(self) -> &'static str {
        match self {
            Self::Light => "/com/lantharos/kestrel/live-wallpaper",
            Self::Dark => "/com/lantharos/kestrel/live-wallpaper-dark",
        }
    }

    pub fn focus_key(self) -> &'static str {
        match self {
            Self::Light => "/com/lantharos/kestrel/wallpaper-focus",
            Self::Dark => "/com/lantharos/kestrel/wallpaper-focus-dark",
        }
    }

    pub fn picture(self, snapshot: &Snapshot) -> String {
        snapshot.text(self.picture_key()).unwrap_or_default()
    }

    pub fn live(self, snapshot: &Snapshot) -> String {
        snapshot.text(self.live_key()).unwrap_or_default()
    }

    pub fn focus(self, snapshot: &Snapshot) -> (f64, f64) {
        let (x, y) = snapshot.point(self.focus_key()).unwrap_or(CENTER);
        (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Hidden,
    Tiled,
    Centered,
    Scaled,
    Stretched,
    Zoom,
    Spanned,
}

impl Style {
    pub fn current(snapshot: &Snapshot) -> Self {
        match snapshot.text(PICTURE_OPTIONS).as_deref() {
            Some("none") => Self::Hidden,
            Some("wallpaper") => Self::Tiled,
            Some("centered") => Self::Centered,
            Some("scaled") => Self::Scaled,
            Some("stretched") => Self::Stretched,
            Some("spanned") => Self::Spanned,
            _ => Self::Zoom,
        }
    }
}
