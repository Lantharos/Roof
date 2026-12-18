use std::time::Duration;

use luft_daylight::{Daylight, Plan, Schedule};

use crate::config::Config;
use crate::schedule;

#[derive(Default)]
pub(crate) struct DarkStyle {
    evaluated_at: Option<glib::DateTime>,
}

impl DarkStyle {
    pub(crate) fn restart(&mut self) {
        self.evaluated_at = None;
    }

    pub(crate) fn next_wake(
        &self,
        config: &Config,
        now: &glib::DateTime,
        daylight: Option<&Daylight>,
    ) -> Option<Duration> {
        let scheduled = Schedule::parse(&config.dark, config.dark_window())?;
        let hour = luft_daylight::hours(now);
        let targets = match (scheduled, daylight) {
            (Schedule::Sunset { .. }, Some(Daylight::Sun(sun))) => [sun.sunrise, sun.sunset],
            (Schedule::Sunset { unlocated }, None) => [unlocated.from, unlocated.to],
            (Schedule::Custom(window), _) => [window.from, window.to],
            _ => return Some(Duration::from_secs(3600)),
        };
        Some(schedule::duration_until(hour, &targets))
    }

    pub(crate) fn wanted(
        &mut self,
        config: &Config,
        now: &glib::DateTime,
        daylight: Option<&Daylight>,
    ) -> Option<&'static str> {
        let Some(plan) = plan(config, daylight) else {
            self.evaluated_at = None;
            return None;
        };
        let due = self
            .evaluated_at
            .as_ref()
            .is_none_or(|evaluated_at| plan.passed_change(evaluated_at, now));
        self.evaluated_at = Some(now.clone());
        let scheme = if plan.is_dark(now) {
            "prefer-dark"
        } else {
            "default"
        };
        (due && config.scheme != scheme).then_some(scheme)
    }
}

fn plan(config: &Config, daylight: Option<&Daylight>) -> Option<Plan> {
    Schedule::parse(&config.dark, config.dark_window()).map(|schedule| schedule.plan(daylight))
}
