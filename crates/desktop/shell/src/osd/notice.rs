use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use async_channel::{Receiver, Sender};
use feeds::outbox::Outbox;
use serde_json::{Map, Value, json};
use status::{bus, screensaver};

const NAME: &str = "com.lantharos.Roof.Osd";
const PATH: &str = "/com/lantharos/Roof/Osd";

#[derive(Default)]
pub(crate) struct Notice {
    pub(crate) icon: String,
    pub(crate) label: Option<String>,
    pub(crate) level: Option<f64>,
    pub(crate) max: Option<f64>,
    pub(crate) levels: Option<Vec<(String, f64)>>,
}

impl Notice {
    pub(crate) fn icon(icon: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            ..Self::default()
        }
    }

    pub(crate) fn labelled(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..Self::icon(icon)
        }
    }

    pub(crate) fn level(icon: impl Into<String>, level: f64, max: f64) -> Self {
        Self {
            level: Some(level),
            max: Some(max),
            ..Self::icon(icon)
        }
    }
}

enum LockScreen {
    Shown(String),
    PowerMenu,
}

#[derive(Clone)]
pub(crate) struct Osd {
    outbox: Outbox,
    locked: Arc<AtomicBool>,
    lock_screen: Sender<LockScreen>,
    serial: Arc<AtomicU64>,
}

impl Osd {
    pub(crate) fn start(outbox: Outbox) -> Self {
        let (lock_screen, shown) = async_channel::unbounded();
        let locked = Arc::new(AtomicBool::new(false));
        let following = locked.clone();
        bus::run("the lock state can't be followed", async move || {
            let changed = |active| following.store(active, Ordering::Relaxed);
            screensaver::follow(&bus::session().await?, changed).await
        });
        bus::run("the lock screen won't show notices", move || serve(shown));
        Self {
            outbox,
            locked,
            lock_screen,
            serial: Arc::default(),
        }
    }

    pub(crate) fn locked(&self) -> bool {
        self.locked.load(Ordering::Relaxed)
    }

    pub(crate) fn show(&self, notice: Notice) {
        let mut shown = Map::new();
        shown.insert(
            "serial".into(),
            json!(self.serial.fetch_add(1, Ordering::Relaxed)),
        );
        shown.insert("icon".into(), json!(notice.icon));
        if let Some(label) = notice.label {
            shown.insert("label".into(), json!(label));
        }
        if let Some(level) = notice.level {
            shown.insert("level".into(), json!(level));
        }
        if let Some(max) = notice.max {
            shown.insert("max".into(), json!(max));
        }
        if let Some(levels) = notice.levels {
            shown.insert(
                "levels".into(),
                Value::Object(
                    levels
                        .into_iter()
                        .map(|(name, level)| (name, json!(level)))
                        .collect(),
                ),
            );
        }
        let json = Value::Object(shown).to_string();
        if self.locked() {
            let _ = self.lock_screen.try_send(LockScreen::Shown(json));
        } else {
            self.outbox.send("osd", json);
        }
    }

    pub(crate) fn ask_power(&self) {
        let _ = self.lock_screen.try_send(LockScreen::PowerMenu);
    }
}

async fn serve(shown: Receiver<LockScreen>) -> zbus::Result<()> {
    let session = bus::own(NAME).await?;
    while let Ok(asked) = shown.recv().await {
        match asked {
            LockScreen::Shown(json) => {
                let shown = &(json,);
                session
                    .emit_signal(None::<&str>, PATH, NAME, "Shown", shown)
                    .await?;
            }
            LockScreen::PowerMenu => {
                session
                    .emit_signal(None::<&str>, PATH, NAME, "PowerMenu", &())
                    .await?;
            }
        }
    }
    Ok(())
}
