use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

const FOLDER: &str = "/var/lib/kestrel-greeter";
const DEVELOPMENT_FOLDER: &str = "KESTREL_GREETER_STATE_DIR";
const POLICY: &str = "/run/luft/policy/policy.json";

/// What the login screen's settings service keeps for it: who to list, the
/// session to start, Num Lock and the wallpapers people chose for it.
pub(super) struct State {
    folder: PathBuf,
}

pub(super) struct Config {
    pub(super) show_users: bool,
    pub(super) hidden_users: Vec<String>,
    pub(super) default_session: String,
    pub(super) num_lock: bool,
}

pub(super) struct Wallpapers {
    pub(super) light: PathBuf,
    pub(super) dark: PathBuf,
}

/// What an organization decided for the login screen.
#[derive(Default)]
pub(super) struct Policy {
    pub(super) kiosk: Option<String>,
    pub(super) language: Option<String>,
}

impl State {
    pub(super) fn open() -> Self {
        let folder = env::var_os(DEVELOPMENT_FOLDER)
            .filter(|_| cfg!(debug_assertions))
            .map_or_else(|| FOLDER.into(), PathBuf::from);
        Self { folder }
    }

    pub(super) fn config(&self) -> Config {
        let config = read_json(&self.folder.join("config.json"));
        Config {
            show_users: config["showUsers"].as_bool().unwrap_or(true),
            hidden_users: config["hiddenUsers"]
                .as_array()
                .map(|users| {
                    users
                        .iter()
                        .filter_map(Value::as_str)
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default(),
            default_session: config["defaultSession"].as_str().unwrap_or_default().into(),
            num_lock: config["numLock"].as_bool().unwrap_or(true),
        }
    }

    /// The way `uid` signed in with last.
    pub(super) fn method(&self, uid: u32) -> Option<String> {
        fs::read_to_string(self.user_folder(uid).join("sign-in-method")).ok()
    }

    fn user_folder(&self, uid: u32) -> PathBuf {
        self.folder.join("users").join(uid.to_string())
    }

    /// The wallpaper everyone shares, or else the one `uid` chose.
    pub(super) fn wallpapers(&self, uid: Option<u32>) -> Option<Wallpapers> {
        let shared = self.folder.join("shared");
        let own = uid.map(|uid| self.user_folder(uid));
        [Some(shared), own]
            .into_iter()
            .flatten()
            .find_map(|folder| {
                let light = folder.join("wallpaper.jpg");
                let dark = folder.join("wallpaper-dark.jpg");
                light.exists().then(|| Wallpapers {
                    dark: if dark.exists() { dark } else { light.clone() },
                    light,
                })
            })
    }
}

impl Policy {
    pub(super) fn read() -> Self {
        let policy = read_json(Path::new(POLICY));
        let text = |value: &Value| value.as_str().map(String::from);
        Self {
            kiosk: text(&policy["kiosk"]["account"]),
            language: text(&policy["region"]["language"]),
        }
    }
}

pub(super) fn read_json(path: &Path) -> Value {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Value::Null)
}
