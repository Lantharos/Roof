use gvdb::read::File;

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
        let Ok(file) = File::from_file(&self.database) else {
            return Accessibility::default();
        };
        let Ok(table) = file.hash_table() else {
            return Accessibility::default();
        };
        let enabled = |key: &str| table.get::<bool>(key).unwrap_or(false);
        Accessibility {
            screen_reader: enabled(SCREEN_READER),
            zoom: enabled(ZOOM),
            keyboard: enabled(KEYBOARD),
            high_contrast: enabled(HIGH_CONTRAST),
            dwell_click: enabled(DWELL_CLICK),
            larger_text: table.get::<f64>(TEXT_SCALE).is_ok_and(|scale| scale > 1.0),
        }
    }
}
