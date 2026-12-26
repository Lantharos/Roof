use std::f64::consts::PI;
use std::time::{Duration, Instant};

use zbus::{Connection, OwnedVariant};

use super::{Light, PROPERTIES, SENSORS, SENSORS_PATH};

const BANDWIDTH_HZ: f64 = 0.1;
const SEND_INTERVAL: Duration = Duration::from_millis(100);
const HEADROOM: f64 = 1.5;

pub(in crate::osd::brightness) struct Ambient {
    enabled: bool,
    present: bool,
    displays_on: bool,
    session_active: bool,
    claimed: bool,
    calibrate: bool,
    full_scale: f64,
    smoothed: f64,
    sampled_at: Option<Instant>,
    sent_at: Option<Instant>,
    target: Option<f64>,
}

impl Ambient {
    pub(in crate::osd::brightness) fn new() -> Self {
        Self {
            enabled: false,
            present: false,
            displays_on: true,
            session_active: true,
            claimed: false,
            calibrate: true,
            full_scale: -1.0,
            smoothed: -1.0,
            sampled_at: None,
            sent_at: None,
            target: None,
        }
    }

    pub(in crate::osd::brightness) fn adjust(&self, value: f64) -> f64 {
        self.target
            .map_or(value, |target| (target + value - 0.5).clamp(0.0, 1.0))
    }

    pub(in crate::osd::brightness) fn recalibrate(&mut self) {
        self.calibrate = true;
    }

    pub(in crate::osd::brightness) fn changed(&mut self, light: Light) -> bool {
        match light {
            Light::Enabled(enabled) => self.enabled = enabled,
            Light::Present(present) => {
                self.present = present;
                if !present {
                    self.claimed = false;
                }
            }
            Light::Level(level) => return self.sample(level),
            Light::DisplaysOn(on) => self.displays_on = on,
            Light::SessionActive(active) => self.session_active = active,
        }
        false
    }

    pub(in crate::osd::brightness) fn claim(
        &mut self,
        system: &Connection,
        controlled: bool,
    ) -> bool {
        let following = controlled && self.enabled && self.present;
        let wanted = following && self.displays_on && self.session_active;
        if wanted == self.claimed {
            return false;
        }
        self.claimed = wanted;
        let method = if wanted { "ClaimLight" } else { "ReleaseLight" };
        let asked = zbus::block_on(system.call_method(
            Some(SENSORS),
            SENSORS_PATH,
            Some(SENSORS),
            method,
            &(),
        ));
        if let Err(error) = asked {
            eprintln!("shell: the light sensor didn't answer {method}: {error}");
        }
        if wanted {
            return level(system).is_some_and(|level| self.sample(level));
        }
        !following && self.target.take().is_some()
    }

    fn sample(&mut self, level: f64) -> bool {
        if !self.claimed || level <= 0.0 {
            return false;
        }
        if self.calibrate {
            self.full_scale = level * HEADROOM;
            if self.smoothed <= 0.0 {
                self.smoothed = 100.0 / HEADROOM;
            }
            self.calibrate = false;
        }
        let now = Instant::now();
        let alpha = self.sampled_at.map_or(0.0, |previous| {
            let time_constant = 1.0 / (2.0 * PI * BANDWIDTH_HZ);
            1.0 / (1.0 + time_constant / (now - previous).as_secs_f64())
        });
        self.sampled_at = Some(now);
        let brightness = (level * 100.0 / self.full_scale).clamp(0.0, 100.0);
        self.smoothed = alpha * brightness + (1.0 - alpha) * self.smoothed;
        if self.sent_at.is_some_and(|sent| now - sent < SEND_INTERVAL) {
            return false;
        }
        self.sent_at = Some(now);
        self.target = Some(self.smoothed / 100.0);
        true
    }
}

fn level(system: &Connection) -> Option<f64> {
    let reply = zbus::block_on(system.call_method(
        Some(SENSORS),
        SENSORS_PATH,
        Some(PROPERTIES),
        "Get",
        &(SENSORS, "LightLevel"),
    ))
    .ok()?;
    f64::try_from(reply.body().deserialize::<OwnedVariant>().ok()?).ok()
}
