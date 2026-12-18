use std::time::Duration;

use luft_daylight::{Window, is_between};

pub(crate) const NEUTRAL: f64 = 6500.0;
const SMEAR_HOURS: f64 = 1.0;
const RAMP_INTERVAL: Duration = Duration::from_secs(60);
const MAX_SLEEP: Duration = Duration::from_secs(3600);

pub(crate) fn hours_until(now: f64, target: f64) -> f64 {
    let delta = (target - now).rem_euclid(24.0);
    if delta < 1e-4 { 24.0 } else { delta }
}

pub(crate) fn duration_until(now: f64, targets: &[f64]) -> Duration {
    let hours = targets
        .iter()
        .map(|&target| hours_until(now, target))
        .fold(24.0_f64, f64::min);
    Duration::from_secs_f64((hours * 3600.0).ceil().clamp(1.0, MAX_SLEEP.as_secs_f64()))
}

pub(crate) fn next_wake(now: f64, window: &Window) -> Duration {
    let span = (window.to - window.from).abs();
    let smear = SMEAR_HOURS.min(span.min(24.0 - span));
    if smear >= 0.01
        && (is_between(now, window.from - smear, window.from)
            || is_between(now, window.to - smear, window.to))
    {
        return RAMP_INTERVAL;
    }
    duration_until(
        now,
        &[
            window.from - smear,
            window.from,
            window.to - smear,
            window.to,
        ],
    )
}

pub(crate) fn temperature(now: f64, window: &Window, warm: f64) -> Option<f64> {
    let span = (window.to - window.from).abs();
    let smear = SMEAR_HOURS.min(span.min(24.0 - span));
    if !is_between(now, window.from - smear, window.to) {
        return None;
    }
    if smear < 0.01 {
        return Some(warm);
    }
    let blend = |factor: f64| (NEUTRAL - warm) * factor + warm;
    if is_between(now, window.from - smear, window.from) {
        return Some(blend(
            1.0 - (now - (window.from - smear)).rem_euclid(24.0) / smear,
        ));
    }
    if is_between(now, window.to - smear, window.to) {
        return Some(blend((now - (window.to - smear)).rem_euclid(24.0) / smear));
    }
    Some(warm)
}
