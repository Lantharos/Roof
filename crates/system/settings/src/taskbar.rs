use gvdb::read::HashTable;
use serde_json::{Value, json};

const KESTREL: &str = "/com/lantharos/kestrel/";
const INTERFACE: &str = "/org/gnome/desktop/interface/";
const DEFAULT_ARRANGEMENT: [(&str, &[&str]); 2] = [
    ("bottom-center", &["gust", "dock"]),
    ("bottom-end", &["tray", "status", "clock"]),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taskbar {
    pub shown: bool,
    pub start_button: bool,
    pub arrangement: Vec<(String, Vec<String>)>,
    pub look: String,
    pub style: String,
    pub size: i32,
    pub auto_hide: String,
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
        Self::read(None)
    }
}

impl Taskbar {
    pub(crate) fn read(table: Option<&HashTable<'_, '_>>) -> Self {
        let flag = |key: &str, fallback: bool| {
            table
                .and_then(|table| table.get::<bool>(&format!("{KESTREL}{key}")).ok())
                .unwrap_or(fallback)
        };
        let text = |key: &str, fallback: &str| {
            table
                .and_then(|table| table.get::<String>(&format!("{KESTREL}{key}")).ok())
                .unwrap_or_else(|| fallback.into())
        };
        let clock = |key: &str| {
            table
                .and_then(|table| table.get::<bool>(&format!("{INTERFACE}{key}")).ok())
                .unwrap_or(false)
        };
        let arrangement = table
            .and_then(|table| {
                table
                    .get::<Vec<(String, Vec<String>)>>(&format!("{KESTREL}taskbar-arrangement"))
                    .ok()
            })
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
            look: text("taskbar-look", "glass"),
            style: text("taskbar-style", "bar"),
            size: table
                .and_then(|table| table.get::<i32>(&format!("{KESTREL}taskbar-size")).ok())
                .unwrap_or(48),
            auto_hide: text("taskbar-auto-hide", "never"),
            show_pinned: flag("taskbar-show-pinned", true),
            displays: text("taskbar-displays", "all"),
            windows_per_display: flag("taskbar-windows-per-display", false),
            windows_per_workspace: flag("taskbar-windows-per-workspace", false),
            badges: flag("taskbar-badges", true),
            flash: flag("taskbar-flash", true),
            rounded_corners: flag("rounded-window-corners", true),
            pure_black: flag("pure-black", false),
            touch_off: table
                .and_then(|table| {
                    table
                        .get::<Vec<String>>(&format!("{KESTREL}touch-taskbar-off"))
                        .ok()
                })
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
            "look": self.look,
            "style": self.style,
            "size": self.size,
            "autoHide": self.auto_hide,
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
