use serde_json::{Value, json};

use crate::Snapshot;

const KESTREL: &str = "/com/lantharos/luft/";
const EDGES: [&str; 4] = ["bottom", "left", "top", "right"];
const INTERFACE: &str = "/org/gnome/desktop/interface/";
const DEFAULT_ARRANGEMENT: [(&str, &[&str]); 2] = [
    ("bottom-center", &["gust", "dock"]),
    ("bottom-end", &["tray", "status", "clock"]),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bar {
    pub edge: &'static str,
    pub shape: String,
    pub look: String,
    pub size: i32,
    pub auto_hide: String,
}

impl Bar {
    fn read(stored: &Snapshot, edge: &'static str) -> Self {
        let path = |key: &str| format!("{KESTREL}taskbar/{edge}/{key}");
        let text = |key: &str, fallback: &str| {
            stored
                .text(&path(key))
                .unwrap_or_else(|| fallback.to_owned())
        };
        Self {
            edge,
            shape: text("shape", "bar"),
            look: text("look", "glass"),
            size: stored.integer(&path("size"), 48),
            auto_hide: text("auto-hide", "never"),
        }
    }

    fn json(&self) -> Value {
        json!({
            "shape": self.shape,
            "look": self.look,
            "size": self.size,
            "autoHide": self.auto_hide,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taskbar {
    pub shown: bool,
    pub start_button: bool,
    pub arrangement: Vec<(String, Vec<String>)>,
    pub bars: [Bar; 4],
    pub show_pinned: bool,
    pub displays: String,
    pub windows_per_display: bool,
    pub windows_per_workspace: bool,
    pub badges: bool,
    pub flash: bool,
    pub rounded_corners: bool,
    pub pure_black: bool,
    pub touch_off: Vec<String>,
    pub weekday: bool,
    pub battery_percentage: bool,
    pub seconds: bool,
}

impl Default for Taskbar {
    fn default() -> Self {
        Self::read(&Snapshot::default())
    }
}

impl Taskbar {
    pub(crate) fn read(stored: &Snapshot) -> Self {
        let flag = |key: &str, fallback: bool| stored.flag(&format!("{KESTREL}{key}"), fallback);
        let text = |key: &str, fallback: &str| {
            stored
                .text(&format!("{KESTREL}{key}"))
                .unwrap_or_else(|| fallback.into())
        };
        let clock = |key: &str| stored.flag(&format!("{INTERFACE}{key}"), false);
        let arrangement = stored
            .groups(&format!("{KESTREL}taskbar-arrangement"))
            .unwrap_or_else(|| {
                DEFAULT_ARRANGEMENT
                    .iter()
                    .map(|(spot, elements)| {
                        (
                            spot.to_string(),
                            elements.iter().map(|id| id.to_string()).collect(),
                        )
                    })
                    .collect()
            });
        Self {
            shown: flag("taskbar-shown", true),
            start_button: flag("taskbar-gust-button", true),
            arrangement,
            bars: EDGES.map(|edge| Bar::read(stored, edge)),
            show_pinned: flag("taskbar-show-pinned", true),
            displays: text("taskbar-displays", "all"),
            windows_per_display: flag("taskbar-windows-per-display", false),
            windows_per_workspace: flag("taskbar-windows-per-workspace", false),
            badges: flag("taskbar-badges", true),
            flash: flag("taskbar-flash", true),
            rounded_corners: flag("rounded-window-corners", true),
            pure_black: flag("pure-black", false),
            touch_off: stored
                .list(&format!("{KESTREL}touch-taskbar-off"))
                .unwrap_or_default(),
            weekday: clock("clock-show-weekday"),
            battery_percentage: clock("show-battery-percentage"),
            seconds: clock("clock-show-seconds"),
        }
    }

    pub fn json(&self) -> Value {
        json!({
            "shown": self.shown,
            "startButton": self.start_button,
            "arrangement": self.arrangement,
            "bars": self
                .bars
                .iter()
                .map(|bar| (bar.edge.to_owned(), bar.json()))
                .collect::<serde_json::Map<_, _>>(),
            "showPinned": self.show_pinned,
            "displays": self.displays,
            "windowsPerDisplay": self.windows_per_display,
            "windowsPerWorkspace": self.windows_per_workspace,
            "badges": self.badges,
            "flash": self.flash,
            "roundedCorners": self.rounded_corners,
            "pureBlack": self.pure_black,
            "touchOff": self.touch_off,
            "weekday": self.weekday,
            "seconds": self.seconds,
            "batteryPercentage": self.battery_percentage,
        })
    }
}
