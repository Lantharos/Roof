use crate::Snapshot;

const MEDIA_KEYS: &str = "/com/lantharos/kestrel/media-keys/";
const KEYBINDINGS: &str = "/com/lantharos/kestrel/keybindings/";
const CUSTOM: &str = "/com/lantharos/kestrel/media-keys/custom-keybindings";
const LOCK_KEY_NOTICES: &str = "/com/lantharos/kestrel/media-keys/lock-key-notices";

const MEDIA_DEFAULTS: &[(&str, &[&str])] = &[
    ("volume-mute", &["XF86AudioMute"]),
    (
        "volume-down",
        &["XF86AudioLowerVolume", "<Ctrl>XF86AudioLowerVolume"],
    ),
    (
        "volume-up",
        &["XF86AudioRaiseVolume", "<Ctrl>XF86AudioRaiseVolume"],
    ),
    ("volume-mute-quiet", &["<Alt>XF86AudioMute"]),
    (
        "volume-down-quiet",
        &[
            "<Alt>XF86AudioLowerVolume",
            "<Alt><Ctrl>XF86AudioLowerVolume",
        ],
    ),
    (
        "volume-up-quiet",
        &[
            "<Alt>XF86AudioRaiseVolume",
            "<Alt><Ctrl>XF86AudioRaiseVolume",
        ],
    ),
    (
        "volume-down-precise",
        &[
            "<Shift>XF86AudioLowerVolume",
            "<Ctrl><Shift>XF86AudioLowerVolume",
        ],
    ),
    (
        "volume-up-precise",
        &[
            "<Shift>XF86AudioRaiseVolume",
            "<Ctrl><Shift>XF86AudioRaiseVolume",
        ],
    ),
    ("mic-mute", &["XF86AudioMicMute"]),
    ("play", &["XF86AudioPlay", "<Ctrl>XF86AudioPlay"]),
    ("pause", &["XF86AudioPause"]),
    ("stop", &["XF86AudioStop"]),
    ("previous", &["XF86AudioPrev", "<Ctrl>XF86AudioPrev"]),
    ("next", &["XF86AudioNext", "<Ctrl>XF86AudioNext"]),
    ("playback-rewind", &["XF86AudioRewind"]),
    ("playback-forward", &["XF86AudioForward"]),
    ("playback-repeat", &["XF86AudioRepeat"]),
    ("playback-random", &["XF86AudioRandomPlay"]),
    ("keyboard-brightness-up", &["XF86KbdBrightnessUp"]),
    ("keyboard-brightness-down", &["XF86KbdBrightnessDown"]),
    ("keyboard-brightness-toggle", &["XF86KbdLightOnOff"]),
    (
        "touchpad-toggle",
        &["XF86TouchpadToggle", "<Ctrl><Super>XF86TouchpadToggle"],
    ),
    ("touchpad-on", &["XF86TouchpadOn"]),
    ("touchpad-off", &["XF86TouchpadOff"]),
    ("rotate-video-lock", &["<Super>o", "XF86RotationLockToggle"]),
    ("battery-status", &["XF86Battery"]),
    ("rfkill", &["XF86WLAN", "XF86UWB", "XF86RFKill"]),
    ("rfkill-bluetooth", &["XF86Bluetooth"]),
    ("eject", &["XF86Eject"]),
    ("www", &["XF86WWW"]),
    ("email", &["XF86Mail"]),
    ("calculator", &["XF86Calculator"]),
    ("media", &["XF86AudioMedia"]),
    ("home", &["XF86Explorer", "<Super>e"]),
    ("terminal", &["<Super>t"]),
    ("search", &["XF86Search"]),
    ("control-center", &["<Super>i", "XF86Tools"]),
    ("screensaver", &["<Super>l", "XF86ScreenSaver"]),
    ("logout", &["<Control><Alt>Delete"]),
    ("reboot", &[]),
    ("shutdown", &[]),
    ("power", &["XF86PowerOff"]),
    ("suspend", &["XF86Sleep"]),
    ("hibernate", &["XF86Suspend", "XF86Hibernate"]),
    ("magnifier", &["<Alt><Super>8"]),
    ("screenreader", &["<Alt><Super>s"]),
    ("on-screen-keyboard", &[]),
    ("increase-text-size", &[]),
    ("decrease-text-size", &[]),
    ("toggle-contrast", &[]),
    ("magnifier-zoom-in", &["<Alt><Super>equal"]),
    ("magnifier-zoom-out", &["<Alt><Super>minus"]),
];

const BRIGHTNESS_DEFAULTS: &[(&str, &[&str])] = &[
    ("screen-brightness-up", &["XF86MonBrightnessUp"]),
    (
        "screen-brightness-up-monitor",
        &["<Shift>XF86MonBrightnessUp"],
    ),
    ("screen-brightness-down", &["XF86MonBrightnessDown"]),
    (
        "screen-brightness-down-monitor",
        &["<Shift>XF86MonBrightnessDown"],
    ),
    ("screen-brightness-cycle", &["XF86MonBrightnessCycle"]),
    (
        "screen-brightness-cycle-monitor",
        &["<Shift>XF86MonBrightnessCycle"],
    ),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub name: &'static str,
    pub accelerators: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomShortcut {
    pub binding: String,
    pub command: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaKeys {
    pub bindings: Vec<Binding>,
    pub custom: Vec<CustomShortcut>,
    pub lock_key_notices: bool,
}

impl Snapshot {
    pub fn media_keys(&self) -> MediaKeys {
        let bindings = [
            (MEDIA_KEYS, MEDIA_DEFAULTS),
            (KEYBINDINGS, BRIGHTNESS_DEFAULTS),
        ]
        .into_iter()
        .flat_map(|(folder, defaults)| {
            defaults.iter().map(move |&(name, fallback)| Binding {
                name,
                accelerators: self
                    .list(&format!("{folder}{name}"))
                    .unwrap_or_else(|| fallback.iter().map(|key| key.to_string()).collect()),
            })
        })
        .collect();
        let custom = self
            .list(CUSTOM)
            .unwrap_or_default()
            .iter()
            .map(|path| CustomShortcut {
                binding: self.text(&format!("{path}binding")).unwrap_or_default(),
                command: self.text(&format!("{path}command")).unwrap_or_default(),
            })
            .filter(|shortcut| !shortcut.binding.is_empty() && !shortcut.command.is_empty())
            .collect();
        MediaKeys {
            bindings,
            custom,
            lock_key_notices: self.flag(LOCK_KEY_NOTICES, true),
        }
    }
}
