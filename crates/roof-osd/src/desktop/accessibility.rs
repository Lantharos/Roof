use roof_settings::Snapshot;

use super::dconf;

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

pub(crate) fn toggle(key: &str) {
    let enabled = Snapshot::current().flag(key, false);
    dconf::write(key, &(!enabled).to_string());
}

pub(crate) fn text_size(larger: bool) {
    let step = if larger {
        TEXT_SIZE_STEP
    } else {
        -TEXT_SIZE_STEP
    };
    let wanted = Snapshot::current().number(TEXT_SCALE, 1.0) + step;
    let closest = closest_text_size(wanted);
    if closest == 1.0 {
        dconf::reset(TEXT_SCALE);
    } else {
        dconf::write(TEXT_SCALE, &format!("{closest:?}"));
    }
}

fn closest_text_size(wanted: f64) -> f64 {
    TEXT_SIZES
        .into_iter()
        .min_by(|a, b| (a - wanted).abs().total_cmp(&(b - wanted).abs()))
        .expect("there are text sizes")
}

pub(crate) fn zoom(closer: bool) {
    let step = if closer { 1.0 } else { -1.0 };
    let factor = (Snapshot::current().number(MAGNIFICATION, DEFAULT_MAGNIFICATION) + step).round();
    dconf::write(MAGNIFICATION, &format!("{factor:?}"));
}
