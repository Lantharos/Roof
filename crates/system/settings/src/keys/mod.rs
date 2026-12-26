mod accelerators;
pub(crate) mod layouts;
mod media_keys;

use crate::Snapshot;

pub use accelerators::bound as bound_accelerators;
pub use layouts::LayoutName;
pub use media_keys::{Binding, CustomShortcut, MediaKeys};

const OVERLAY_KEY: &str = "/com/lantharos/luft/keybindings/overlay-key";
const KEYBINDINGS: &str = "/com/lantharos/luft/keybindings/";
const SEARCH: &str = "/com/lantharos/luft/media-keys/search";
const WM_KEYBINDINGS: &str = "/org/gnome/desktop/wm/keybindings/";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub tiling: std::collections::BTreeMap<String, Vec<String>>,
    pub start: Vec<String>,
    pub focus_notification: Vec<String>,
    pub notifications: Vec<String>,
    pub quick: Vec<String>,
    pub search: Vec<String>,
    pub next_layout: Vec<String>,
    pub previous_layout: Vec<String>,
    pub switch_windows: Vec<String>,
    pub switch_windows_backward: Vec<String>,
    pub switch_group: Vec<String>,
    pub switch_group_backward: Vec<String>,
    pub close_in_switcher: Vec<String>,
    pub clipboard: Vec<String>,
    pub emoji: Vec<String>,
    pub task_view: Vec<String>,
    pub cycle_windows: Vec<String>,
    pub cycle_windows_backward: Vec<String>,
    pub cycle_group: Vec<String>,
    pub cycle_group_backward: Vec<String>,
    pub show_desktop: Vec<String>,
    pub switch_monitor: Vec<String>,
    pub switch_panels: Vec<String>,
    pub switch_panels_backward: Vec<String>,
    pub system_monitor: Vec<String>,
    pub screenshot_ui: Vec<String>,
    pub screen_recording_ui: Vec<String>,
    pub screenshot_window: Vec<String>,
    pub screenshot: Vec<String>,
}

impl Keys {
    pub(crate) fn read(stored: &Snapshot) -> Self {
        let keys = |name: &str, defaults: &[&str]| {
            stored
                .list(&format!("{KEYBINDINGS}{name}"))
                .unwrap_or_else(|| defaults.iter().map(|key| key.to_string()).collect())
        };
        let window_keys = |name: &str, defaults: &[&str]| {
            stored
                .list(&format!("{WM_KEYBINDINGS}{name}"))
                .unwrap_or_else(|| defaults.iter().map(|key| key.to_string()).collect())
        };
        let switching = |applications: &str, windows: &str, defaults: &[&str]| -> Vec<String> {
            window_keys(applications, defaults)
                .into_iter()
                .filter(|key| !key.contains("<Super>"))
                .chain(window_keys(windows, &[]))
                .collect()
        };
        let overlay = stored.text(OVERLAY_KEY).unwrap_or_else(|| "Super_L".into());
        Self {
            tiling: [
                ("snap-layouts", &["<Super>z"][..]),
                ("tiling-focus-left", &["<Super>Left"][..]),
                ("tiling-focus-right", &["<Super>Right"][..]),
                ("tiling-focus-up", &["<Super>Up"][..]),
                ("tiling-focus-down", &["<Super>Down"][..]),
                ("tiling-move-left", &["<Super><Shift>Left"][..]),
                ("tiling-move-right", &["<Super><Shift>Right"][..]),
                ("tiling-move-up", &["<Super><Shift>Up"][..]),
                ("tiling-move-down", &["<Super><Shift>Down"][..]),
                ("tiling-resize-left", &["<Super><Control>Left"][..]),
                ("tiling-resize-right", &["<Super><Control>Right"][..]),
                ("tiling-resize-up", &["<Super><Control>Up"][..]),
                ("tiling-resize-down", &["<Super><Control>Down"][..]),
                ("tiling-toggle-floating", &["<Super>f"][..]),
                ("tiling-cycle-width", &["<Super>r"][..]),
                ("tiling-center-column", &["<Super>c"][..]),
                ("tiling-maximize-column", &["<Super><Shift>f"][..]),
                ("tiling-expand-column", &["<Super><Control>f"][..]),
                ("tiling-focus-first", &["<Super>Home"][..]),
                ("tiling-focus-last", &["<Super>End"][..]),
                ("tiling-move-first", &["<Super><Shift>Home"][..]),
                ("tiling-move-last", &["<Super><Shift>End"][..]),
                ("tiling-overview", &["<Super>w"][..]),
                (
                    "tiling-stack-left",
                    &["<Super><Control><Shift>Left", "<Super>bracketleft"][..],
                ),
                (
                    "tiling-stack-right",
                    &["<Super><Control><Shift>Right", "<Super>bracketright"][..],
                ),
            ]
            .into_iter()
            .map(|(name, defaults)| (name.into(), keys(name, defaults)))
            .collect(),
            start: std::iter::once(overlay)
                .chain(keys("toggle-gust", &[]))
                .filter(|key| !key.is_empty())
                .collect(),
            focus_notification: keys("focus-active-notification", &[]),
            notifications: keys("toggle-message-tray", &["<Super>n", "<Super>m"]),
            quick: keys("toggle-quick-settings", &["<Super>s"]),
            search: stored
                .list(SEARCH)
                .unwrap_or_else(|| vec!["XF86Search".into()]),
            next_layout: window_keys("switch-input-source", &["<Super>space", "XF86Keyboard"]),
            previous_layout: window_keys(
                "switch-input-source-backward",
                &["<Shift><Super>space", "<Shift>XF86Keyboard"],
            ),
            switch_windows: switching(
                "switch-applications",
                "switch-windows",
                &["<Super>Tab", "<Alt>Tab"],
            ),
            switch_windows_backward: switching(
                "switch-applications-backward",
                "switch-windows-backward",
                &["<Shift><Super>Tab", "<Shift><Alt>Tab"],
            ),
            switch_group: window_keys("switch-group", &["<Super>Above_Tab", "<Alt>Above_Tab"]),
            switch_group_backward: window_keys(
                "switch-group-backward",
                &["<Shift><Super>Above_Tab", "<Shift><Alt>Above_Tab"],
            ),
            close_in_switcher: keys("switcher-close-window", &["<Alt>w"]),
            clipboard: keys("clipboard-history", &["<Super>v"]),
            emoji: keys("emoji-picker", &["<Super>period", "<Super>semicolon"]),
            task_view: window_keys("switch-applications", &["<Super>Tab", "<Alt>Tab"])
                .into_iter()
                .filter(|key| key.contains("<Super>"))
                .collect(),
            cycle_windows: window_keys("cycle-windows", &["<Alt>Escape"]),
            cycle_windows_backward: window_keys("cycle-windows-backward", &["<Shift><Alt>Escape"]),
            cycle_group: window_keys("cycle-group", &["<Alt>F6"]),
            cycle_group_backward: window_keys("cycle-group-backward", &["<Shift><Alt>F6"]),
            show_desktop: window_keys("show-desktop", &[]),
            switch_monitor: keys("switch-monitor", &["<Super>p", "XF86Display"]),
            switch_panels: window_keys("switch-panels", &["<Control><Alt>Tab"]),
            switch_panels_backward: window_keys(
                "switch-panels-backward",
                &["<Shift><Control><Alt>Tab"],
            ),
            system_monitor: keys("system-monitor", &["<Control><Shift>Escape"]),
            screenshot_ui: keys("show-screenshot-ui", &["Print", "<Super><Shift>s"]),
            screen_recording_ui: keys("show-screen-recording-ui", &["<Ctrl><Shift><Alt>R"]),
            screenshot_window: keys("screenshot-window", &["<Alt>Print"]),
            screenshot: keys("screenshot", &["<Shift>Print"]),
        }
    }
}
