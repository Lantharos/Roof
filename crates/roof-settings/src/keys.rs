const OVERLAY_KEY: &str = "/org/gnome/mutter/overlay-key";
const KEYBINDINGS: &str = "/com/lantharos/kestrel/keybindings/";
const LOCK: &str = "/org/gnome/settings-daemon/plugins/media-keys/screensaver";
const WM_KEYBINDINGS: &str = "/org/gnome/desktop/wm/keybindings/";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub start: Vec<String>,
    pub notifications: Vec<String>,
    pub quick: Vec<String>,
    pub lock: Vec<String>,
    pub next_layout: Vec<String>,
    pub previous_layout: Vec<String>,
}

impl Keys {
    pub(crate) fn read(
        string: impl Fn(&str) -> Option<String>,
        list: impl Fn(&str) -> Option<Vec<String>>,
    ) -> Self {
        let keys = |name: &str, defaults: &[&str]| {
            list(&format!("{KEYBINDINGS}{name}"))
                .unwrap_or_else(|| defaults.iter().map(|key| key.to_string()).collect())
        };
        let window_keys = |name: &str, defaults: &[&str]| {
            list(&format!("{WM_KEYBINDINGS}{name}"))
                .unwrap_or_else(|| defaults.iter().map(|key| key.to_string()).collect())
        };
        let overlay = string(OVERLAY_KEY).unwrap_or_else(|| "Super_L".into());
        Self {
            start: std::iter::once(overlay)
                .chain(keys("toggle-gust", &[]))
                .filter(|key| !key.is_empty())
                .collect(),
            notifications: keys("toggle-message-tray", &["<Super>n", "<Super>m"]),
            quick: keys("toggle-quick-settings", &["<Super>s"]),
            lock: list(LOCK).unwrap_or_else(|| vec!["<Super>l".into()]),
            next_layout: window_keys("switch-input-source", &["<Super>space", "XF86Keyboard"]),
            previous_layout: window_keys(
                "switch-input-source-backward",
                &["<Shift><Super>space", "<Shift>XF86Keyboard"],
            ),
        }
    }
}
