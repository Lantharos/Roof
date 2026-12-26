use std::cell::Cell;

use settings::Snapshot;
use zbus::Connection;

use crate::devices::BACKLIGHT;
use crate::osd::notice::{Notice, Osd};

const IDLE_DIM: &str = "/com/lantharos/luft/power/idle-dim";
const IDLE_BRIGHTNESS: &str = "/com/lantharos/luft/power/idle-brightness";
const DEFAULT_IDLE_BRIGHTNESS: i32 = 30;

#[derive(Clone, Copy)]
pub(crate) enum KeyboardStep {
    Up,
    Down,
    Toggle,
}

#[derive(Default)]
pub(super) struct Keyboard {
    before_dim: Cell<Option<i32>>,
}

impl Keyboard {
    pub(super) async fn step(
        &self,
        session: &Connection,
        osd: &Osd,
        step: KeyboardStep,
    ) -> zbus::Result<()> {
        let method = match step {
            KeyboardStep::Up => "StepUp",
            KeyboardStep::Down => "StepDown",
            KeyboardStep::Toggle => "Toggle",
        };
        let percentage: i32 = BACKLIGHT.proxy(session).await?.call(method, &()).await?;
        self.before_dim.set(None);
        osd.show(Notice::level(
            "keyboard-brightness",
            f64::from(percentage) / 100.0,
            1.0,
        ));
        Ok(())
    }

    pub(super) async fn dim(&self, session: &Connection, dimmed: bool) {
        let Ok(light) = BACKLIGHT.proxy(session).await else {
            return;
        };
        if !dimmed {
            if let Some(level) = self.before_dim.take() {
                let _ = light.set_property("Brightness", level).await;
            }
            return;
        }
        let settings = Snapshot::current();
        if !settings.flag(IDLE_DIM, true) || self.before_dim.get().is_some() {
            return;
        }
        let Ok(level) = light.get_property::<i32>("Brightness").await else {
            return;
        };
        let target = settings.integer(IDLE_BRIGHTNESS, DEFAULT_IDLE_BRIGHTNESS);
        if target < level && light.set_property("Brightness", target).await.is_ok() {
            self.before_dim.set(Some(level));
        }
    }
}
