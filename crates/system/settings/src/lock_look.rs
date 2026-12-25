use serde_json::{Value, json};

use crate::Snapshot;

const KEYS: &str = "/com/lantharos/luft/";

#[derive(Clone, Debug, PartialEq)]
pub struct LockLook {
    pub picture: Option<std::path::PathBuf>,
    pub transition: String,
    pub clock: String,
    pub clock_color: String,
    pub clock_size: f64,
    pub date: String,
    pub material: String,
    pub clock_place: String,
    pub widgets_place: String,
    pub sign_in_place: String,
    pub widgets: Vec<String>,
}

impl Default for LockLook {
    fn default() -> Self {
        Self::read(|_| None, |_| None, |_| None)
    }
}

impl LockLook {
    pub fn of(settings: &Snapshot) -> Self {
        Self::read(
            |key| settings.text(key),
            |key| Some(settings.number(key, 0.6)),
            |key| settings.list(key),
        )
    }

    pub(crate) fn read(
        string: impl Fn(&str) -> Option<String>,
        number: impl Fn(&str) -> Option<f64>,
        list: impl Fn(&str) -> Option<Vec<String>>,
    ) -> Self {
        let text = |key: &str, default: &str| {
            string(&format!("{KEYS}{key}")).unwrap_or_else(|| default.into())
        };
        let mut picture = text("lock-screen-picture", "");
        if picture.ends_with('/') {
            picture = text("lock-screen-picture-shown", "");
        }
        Self {
            picture: crate::to_path(&picture),
            transition: text("lock-screen-transition", "fade"),
            clock: text("lock-screen-clock", "monument"),
            clock_color: text("lock-screen-clock-color", ""),
            clock_size: number(&format!("{KEYS}lock-screen-clock-size")).unwrap_or(0.6),
            date: text("lock-screen-date", "above"),
            material: text("lock-screen-material", "frosted"),
            clock_place: text("lock-screen-clock-place", "top-center"),
            widgets_place: text("lock-screen-widgets-place", "middle-center"),
            sign_in_place: text("lock-screen-sign-in-place", "bottom-center"),
            widgets: list(&format!("{KEYS}lock-screen-widgets")).unwrap_or_default(),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "picture": self.picture,
            "transition": self.transition,
            "clock": self.clock,
            "clockColor": self.clock_color,
            "clockSize": self.clock_size,
            "date": self.date,
            "material": self.material,
            "places": {
                "clock": self.clock_place,
                "widgets": self.widgets_place,
                "signIn": self.sign_in_place,
            },
            "widgets": self.widgets,
        })
    }
}
