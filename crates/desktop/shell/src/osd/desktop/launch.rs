use std::env;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use adler_apps::{app_in_category, default_app};
use feeds::outbox::Outbox;
use serde_json::json;

const SETTINGS: &str = "com.lantharos.settings";
const NEW_WINDOW: &[&str] = &["home", "terminal"];

#[derive(Clone)]
pub(crate) struct Launcher {
    outbox: Outbox,
    serial: Arc<AtomicU64>,
}

impl Launcher {
    pub(crate) fn new(outbox: Outbox) -> Self {
        Self {
            outbox,
            serial: Arc::default(),
        }
    }

    pub(crate) fn command(&self, argv: &[&str]) {
        self.send(json!({ "command": argv, "uris": [] }));
    }

    fn app(&self, app: &str, uris: &[String], focus: bool) {
        self.send(json!({ "app": app, "uris": uris, "focus": focus }));
    }

    fn send(&self, mut asked: serde_json::Value) {
        asked["serial"] = json!(self.serial.fetch_add(1, Ordering::Relaxed));
        self.outbox.send("launch", asked.to_string());
    }

    pub(crate) fn open(&self, launcher: &str) {
        let home = || {
            env::var("HOME")
                .map(|home| vec![format!("file://{home}")])
                .unwrap_or_default()
        };
        let (app, uris) = match launcher {
            "www" => (default_app("x-scheme-handler/http"), Vec::new()),
            "email" => (default_app("x-scheme-handler/mailto"), Vec::new()),
            "media" => (default_app("audio/x-vorbis+ogg"), Vec::new()),
            "home" => (default_app("inode/directory"), home()),
            "terminal" => (app_in_category("TerminalEmulator"), Vec::new()),
            "calculator" => (app_in_category("Calculator"), Vec::new()),
            "control-center" => (Some(SETTINGS.to_owned()), Vec::new()),
            _ => (None, Vec::new()),
        };
        let focus = !NEW_WINDOW.contains(&launcher);
        if let Some(app) = app {
            self.app(&app, &uris, focus);
        }
    }
}
