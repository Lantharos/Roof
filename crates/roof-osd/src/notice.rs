use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use roof_status::outbox::Outbox;
use roof_status::screensaver;
use serde_json::{Map, Value, json};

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
    pub(crate) fn start(outbox: Outbox) -> Result<Self, adler::Error> {
        let (lock_screen, shown) = mpsc::channel();
        let locked = Arc::new(AtomicBool::new(false));
        let following = locked.clone();
        thread::Builder::new()
            .name("roof-osd-lock".into())
            .spawn(move || {
                if let Err(error) = serve(shown, following) {
                    eprintln!("roof-osd: the lock screen won't show notices: {error}");
                }
            })?;
        Ok(Self {
            outbox,
            locked,
            lock_screen,
            serial: Arc::default(),
        })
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
            let _ = self.lock_screen.send(LockScreen::Shown(json));
        } else {
            self.outbox.send("osd", json);
        }
    }

    pub(crate) fn ask_power(&self) {
        let _ = self.lock_screen.send(LockScreen::PowerMenu);
    }
}

fn serve(shown: Receiver<LockScreen>, locked: Arc<AtomicBool>) -> zbus::Result<()> {
    let bus = zbus::block_on(zbus::connection::Builder::session().name(NAME).build())?;
    let following = bus.clone();
    thread::Builder::new()
        .name("roof-osd-locked".into())
        .spawn(move || {
            let followed = zbus::block_on(screensaver::follow(&following, |active| {
                locked.store(active, Ordering::Relaxed)
            }));
            if let Err(error) = followed {
                eprintln!("roof-osd: the lock state can't be followed: {error}");
            }
        })
        .expect("threads start");
    for asked in shown {
        let emitted = match asked {
            LockScreen::Shown(json) => {
                zbus::block_on(bus.emit_signal(None::<&str>, PATH, NAME, "Shown", &(json,)))
            }
            LockScreen::PowerMenu => {
                zbus::block_on(bus.emit_signal(None::<&str>, PATH, NAME, "PowerMenu", &()))
            }
        };
        emitted?;
    }
    Ok(())
}
