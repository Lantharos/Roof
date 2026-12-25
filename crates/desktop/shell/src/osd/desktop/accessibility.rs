use settings::Snapshot;
use zgvariant::Variant;

pub(crate) const MAGNIFIER: &str = "/org/gnome/desktop/a11y/applications/screen-magnifier-enabled";
pub(crate) const SCREEN_READER: &str = "/org/gnome/desktop/a11y/applications/screen-reader-enabled";
pub(crate) const SCREEN_KEYBOARD: &str =
    "/org/gnome/desktop/a11y/applications/screen-keyboard-enabled";
pub(crate) const HIGH_CONTRAST: &str = "/org/gnome/desktop/a11y/interface/high-contrast";
const TEXT_SCALE: &str = "/org/gnome/desktop/interface/text-scaling-factor";
const MAGNIFICATION: &str = "/org/gnome/desktop/a11y/magnifier/mag-factor";
const TEXT_SIZES: [f64; 4] = [0.75, 1.0, 1.25, 1.5];
const TEXT_SIZE_STEP: f64 = 0.25;
const DEFAULT_MAGNIFICATION: f64 = 2.0;

#[derive(Clone, Copy)]
pub(crate) enum Adjust {
    Toggle(&'static str),
    TextSize { larger: bool },
    Zoom { closer: bool },
}

impl Adjust {
    /// The setting to write, where no value puts it back to its default.
    pub(crate) fn change(self) -> (&'static str, Option<Variant<'static>>) {
        let settings = Snapshot::current();
        match self {
            Self::Toggle(key) => (key, Some((!settings.flag(key, false)).into())),
            Self::TextSize { larger } => {
                let step = if larger {
                    TEXT_SIZE_STEP
                } else {
                    -TEXT_SIZE_STEP
                };
                let size = closest_text_size(settings.number(TEXT_SCALE, 1.0) + step);
                (TEXT_SCALE, (size != 1.0).then(|| size.into()))
            }
            Self::Zoom { closer } => {
                let step = if closer { 1.0 } else { -1.0 };
                let factor = settings.number(MAGNIFICATION, DEFAULT_MAGNIFICATION) + step;
                (MAGNIFICATION, Some(factor.round().clamp(1.0, 32.0).into()))
            }
        }
    }
}

fn closest_text_size(wanted: f64) -> f64 {
    TEXT_SIZES
        .into_iter()
        .min_by(|a, b| (a - wanted).abs().total_cmp(&(b - wanted).abs()))
        .expect("there are text sizes")
}
