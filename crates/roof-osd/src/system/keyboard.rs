use roof_settings::Snapshot;
use zbus::Connection;

use super::uncached;
use crate::notice::{Notice, Osd};

const UPOWER: &str = "org.freedesktop.UPower";
const PATH: &str = "/org/freedesktop/UPower/KbdBacklight";
const BACKLIGHT: &str = "org.freedesktop.UPower.KbdBacklight";
const IDLE_DIM: &str = "/com/lantharos/kestrel/power/idle-dim";
const IDLE_BRIGHTNESS: &str = "/com/lantharos/kestrel/power/idle-brightness";
const DEFAULT_IDLE_BRIGHTNESS: i32 = 30;
const STEPS: i32 = 20;

#[derive(Clone, Copy)]
pub(crate) enum KeyboardStep {
    Up,
    Down,
    Toggle,
}

#[derive(Default)]
pub(super) struct Keyboard {
    before_off: Option<i32>,
    before_dim: Option<i32>,
}

struct Light {
    level: i32,
    most: i32,
}

async fn read(system: &Connection) -> zbus::Result<Light> {
    let backlight = uncached(system, UPOWER, PATH, BACKLIGHT).await?;
    let most: i32 = backlight.call("GetMaxBrightness", &()).await?;
    let level: i32 = backlight.call("GetBrightness", &()).await?;
    Ok(Light { level, most })
}

async fn set(system: &Connection, level: i32) -> zbus::Result<()> {
    uncached(system, UPOWER, PATH, BACKLIGHT)
        .await?
        .call::<_, _, ()>("SetBrightness", &(level,))
        .await
}

impl Keyboard {
    pub(super) async fn step(&mut self, system: &Connection, osd: &Osd, step: KeyboardStep) {
        let light = match read(system).await {
            Ok(light) if light.most > 0 => light,
            Ok(_) => return,
            Err(error) => {
                eprintln!("roof-osd: the keyboard backlight isn't there: {error}");
                return;
            }
        };
        let jump = if light.most < STEPS {
            1
        } else {
            light.most / STEPS
        };
        let level = match step {
            KeyboardStep::Up => (light.level + jump).min(light.most),
            KeyboardStep::Down => (light.level - jump).max(0),
            KeyboardStep::Toggle if light.level > 0 => {
                self.before_off = Some(light.level);
                0
            }
            KeyboardStep::Toggle => self.before_off.take().unwrap_or(light.most),
        };
        self.before_dim = None;
        if let Err(error) = set(system, level).await {
            eprintln!("roof-osd: the keyboard backlight didn't change: {error}");
            return;
        }
        osd.show(Notice::level(
            "keyboard-brightness",
            f64::from(level) / f64::from(light.most),
            1.0,
        ));
    }

    pub(super) async fn dim(&mut self, system: &Connection, dimmed: bool) {
        let Ok(light) = read(system).await else {
            return;
        };
        if !dimmed {
            if let Some(level) = self.before_dim.take() {
                let _ = set(system, level).await;
            }
            return;
        }
        let settings = Snapshot::current();
        if !settings.flag(IDLE_DIM, true) || light.most == 0 {
            return;
        }
        let percent = settings.integer(IDLE_BRIGHTNESS, DEFAULT_IDLE_BRIGHTNESS);
        let target = light.level.min(light.most * percent / 100);
        if target < light.level && set(system, target).await.is_ok() {
            self.before_dim = Some(light.level);
        }
    }
}
