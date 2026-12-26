use crate::Watcher;

const SCREEN_READER: &str = "/org/gnome/desktop/a11y/applications/screen-reader-enabled";
const ZOOM: &str = "/org/gnome/desktop/a11y/applications/screen-magnifier-enabled";
const KEYBOARD: &str = "/org/gnome/desktop/a11y/applications/screen-keyboard-enabled";
pub(crate) const HIGH_CONTRAST: &str = "/org/gnome/desktop/a11y/interface/high-contrast";
const DWELL_CLICK: &str = "/org/gnome/desktop/a11y/mouse/dwell-click-enabled";
pub(crate) const TEXT_SCALE: &str = "/org/gnome/desktop/interface/text-scaling-factor";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Accessibility {
    pub screen_reader: bool,
    pub zoom: bool,
    pub keyboard: bool,
    pub high_contrast: bool,
    pub dwell_click: bool,
    pub larger_text: bool,
}

impl Watcher {
    pub fn accessibility(&self) -> Accessibility {
        let stored = self.snapshot();
        let enabled = |key: &str| stored.flag(key, false);
        Accessibility {
            screen_reader: enabled(SCREEN_READER),
            zoom: enabled(ZOOM),
            keyboard: enabled(KEYBOARD),
            high_contrast: enabled(HIGH_CONTRAST),
            dwell_click: enabled(DWELL_CLICK),
            larger_text: stored.number(TEXT_SCALE, 1.0) > 1.0,
        }
    }
}
