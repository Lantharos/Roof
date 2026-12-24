use luft_daylight::{Coordinates, Daylight, Sun, Window};

use crate::config::Config;
use crate::schedule::{self, NEUTRAL};

const DAY_MICROSECONDS: i64 = 24 * 60 * 60 * 1_000_000;

#[derive(Default)]
pub(crate) struct NightLight {
    pub(crate) active: bool,
    pub(crate) paused_at: Option<glib::DateTime>,
    pub(crate) daylight: Option<Daylight>,
    zone: Option<(String, Option<Coordinates>)>,
}

impl NightLight {
    pub(crate) fn sun(&self) -> Option<&Sun> {
        match &self.daylight {
            Some(Daylight::Sun(sun)) => Some(sun),
            _ => None,
        }
    }

    pub(crate) fn pause(&mut self, paused: bool) {
        self.paused_at = paused.then(luft_daylight::now);
    }

    pub(crate) fn update(&mut self, config: &Config, now: &glib::DateTime) -> f64 {
        self.daylight = self
            .coordinates(config)
            .map(|at| luft_daylight::daylight(now, at));
        let (active, temperature) = self.target(config, now);
        self.active = active;
        temperature
    }

    fn coordinates(&mut self, config: &Config) -> Option<Coordinates> {
        if let Some(known) = Coordinates::known(config.coordinates) {
            return Some(known);
        }
        let zone = luft_daylight::timezone()?;
        if self.zone.as_ref().is_none_or(|(known, _)| *known != zone) {
            let coordinates = luft_daylight::zone_coordinates(&zone);
            self.zone = Some((zone, coordinates));
        }
        self.zone.as_ref().and_then(|(_, coordinates)| *coordinates)
    }

    pub(crate) fn next_wake(
        &self,
        config: &Config,
        now: &glib::DateTime,
    ) -> Option<std::time::Duration> {
        if !config.enabled {
            return None;
        }
        let window = self.window(config);
        let hour = luft_daylight::hours(now);
        Some(schedule::next_wake(hour, &window))
    }

    fn window(&self, config: &Config) -> Window {
        match self.sun() {
            Some(sun) if config.automatic => Window {
                from: sun.sunset,
                to: sun.sunrise,
            },
            _ => config.custom_window(),
        }
    }

    fn target(&mut self, config: &Config, now: &glib::DateTime) -> (bool, f64) {
        if !config.enabled {
            return (false, NEUTRAL);
        }
        let window = self.window(config);
        self.resume_after_night(now, &window);
        match schedule::temperature(luft_daylight::hours(now), &window, config.warm) {
            None => (false, NEUTRAL),
            Some(_) if self.paused_at.is_some() => (true, NEUTRAL),
            Some(temperature) => (true, temperature),
        }
    }

    fn resume_after_night(&mut self, now: &glib::DateTime, window: &Window) {
        let Some(paused_at) = &self.paused_at else {
            return;
        };
        let elapsed = now.difference(paused_at).as_microseconds();
        let (paused_hour, hour) = (luft_daylight::hours(paused_at), luft_daylight::hours(now));
        if elapsed >= DAY_MICROSECONDS
            || (elapsed > 0
                && paused_hour != hour
                && (hour == window.to || luft_daylight::is_between(window.to, paused_hour, hour)))
        {
            self.paused_at = None;
        }
    }
}
