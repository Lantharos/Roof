use luft_daylight::Window;
use settings::Snapshot;

const ENABLED: &str = "/com/lantharos/kestrel/night-light/enabled";
const TEMPERATURE: &str = "/com/lantharos/kestrel/night-light/temperature";
const AUTOMATIC: &str = "/com/lantharos/kestrel/night-light/schedule-automatic";
const FROM: &str = "/com/lantharos/kestrel/night-light/schedule-from";
const TO: &str = "/com/lantharos/kestrel/night-light/schedule-to";
pub(crate) const COORDINATES: &str = "/com/lantharos/kestrel/night-light/last-coordinates";
const LOCATION: &str = "/org/gnome/system/location/enabled";
const DARK_SCHEDULE: &str = "/com/lantharos/kestrel/dark-schedule";
const DARK_FROM: &str = "/com/lantharos/kestrel/dark-schedule-from";
const DARK_TO: &str = "/com/lantharos/kestrel/dark-schedule-to";
pub(crate) const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";

const UNKNOWN_PLACE: (f64, f64) = (91.0, 181.0);
const WARM: u32 = 2700;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Config {
    pub(crate) enabled: bool,
    pub(crate) warm: f64,
    pub(crate) automatic: bool,
    pub(crate) custom: (f64, f64),
    pub(crate) coordinates: (f64, f64),
    pub(crate) location: bool,
    pub(crate) dark: String,
    pub(crate) dark_custom: (f64, f64),
    pub(crate) scheme: String,
}

impl Config {
    pub(crate) fn read(settings: &Snapshot) -> Self {
        Self {
            enabled: settings.flag(ENABLED, false),
            warm: f64::from(settings.unsigned(TEMPERATURE, WARM)),
            automatic: settings.flag(AUTOMATIC, true),
            custom: (settings.number(FROM, 20.0), settings.number(TO, 6.0)),
            coordinates: settings.numbers(COORDINATES).unwrap_or(UNKNOWN_PLACE),
            location: settings.flag(LOCATION, false),
            dark: settings.text(DARK_SCHEDULE).unwrap_or_else(|| "off".into()),
            dark_custom: (
                settings.number(DARK_FROM, 20.0),
                settings.number(DARK_TO, 7.0),
            ),
            scheme: settings
                .text(COLOR_SCHEME)
                .unwrap_or_else(|| "default".into()),
        }
    }

    pub(crate) fn wants_location(&self) -> bool {
        self.location && ((self.enabled && self.automatic) || self.dark == "sunset")
    }

    pub(crate) fn custom_window(&self) -> Window {
        Window {
            from: self.custom.0,
            to: self.custom.1,
        }
    }

    pub(crate) fn dark_window(&self) -> Window {
        Window {
            from: self.dark_custom.0,
            to: self.dark_custom.1,
        }
    }

    pub(crate) fn dark_changed(&self, before: &Self) -> bool {
        self.dark != before.dark || self.dark_custom != before.dark_custom
    }
}
