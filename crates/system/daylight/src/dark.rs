use std::time::Duration;

use luft_daylight::{Daylight, Schedule};

use crate::config::Config;

#[derive(Default)]
pub(crate) struct DarkStyle {
    last: Option<(bool, i64)>,
}

impl DarkStyle {
    pub(crate) fn restart(&mut self) {
        self.last = None;
    }

    pub(crate) fn update(
        &mut self,
        config: &Config,
        now: &glib::DateTime,
        daylight: Option<&Daylight>,
    ) -> (Option<&'static str>, Option<Duration>) {
        let Some(schedule) = Schedule::parse(&config.dark, config.dark_window()) else {
            self.restart();
            return (None, None);
        };
        let plan = schedule.plan(daylight);
        let dark = plan.is_dark(now);
        let next = plan.next_change(now);
        let changed = self
            .last
            .is_none_or(|(was_dark, deadline)| was_dark != dark || now.to_unix() >= deadline);
        self.last = Some((dark, now.to_unix() + next.as_secs_f64().ceil() as i64));
        let scheme = if dark { "prefer-dark" } else { "default" };
        let wanted = (changed && config.scheme != scheme).then_some(scheme);
        (wanted, Some(next))
    }
}
