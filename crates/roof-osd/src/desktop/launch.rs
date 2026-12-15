use std::env;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use roof_status::outbox::Outbox;
use serde_json::json;

use super::entries;

const TERMINAL: &str = "com.lantharos.terminal";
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
            "www" => (entries::default_for("x-scheme-handler/http"), Vec::new()),
            "email" => (entries::default_for("x-scheme-handler/mailto"), Vec::new()),
            "media" => (entries::default_for("audio/x-vorbis+ogg"), Vec::new()),
            "home" => (entries::default_for("inode/directory"), home()),
            "terminal" => (
                Some(TERMINAL.to_owned())
                    .filter(|id| entries::exists(id))
                    .or_else(|| entries::first_in("TerminalEmulator")),
                Vec::new(),
            ),
            "calculator" => (entries::first_in("Calculator"), Vec::new()),
            _ => (None, Vec::new()),
        };
        let focus = !NEW_WINDOW.contains(&launcher);
        if let Some(app) = app {
            self.app(&app, &uris, focus);
        }
    }
}
