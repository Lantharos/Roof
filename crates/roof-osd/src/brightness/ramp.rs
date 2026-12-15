use std::time::{Duration, Instant};

use roof_settings::Snapshot;

const STEP: Duration = Duration::from_millis(16);
const DIM: Duration = Duration::from_millis(1500);
const UNDIM: Duration = Duration::from_millis(200);
const REDUCED_DIM: Duration = Duration::from_millis(400);
const DIM_CURVE: [f64; 4] = [0.4, 0.0, 0.6, 1.0];
const DECELERATE: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
const ENCODING_GAMMA: f64 = 2.2;
const REDUCED_MOTION: &str = "/org/gnome/desktop/a11y/interface/reduced-motion";

pub(super) struct Ramp {
    from: f64,
    to: f64,
    started: Instant,
    duration: Duration,
    curve: [f64; 4],
}

pub(super) fn perceived(luminance: f64) -> f64 {
    luminance.powf(1.0 / ENCODING_GAMMA)
}

fn luminance(perceived: f64) -> f64 {
    perceived.powf(ENCODING_GAMMA)
}

impl Ramp {
    pub(super) fn new(from: f64, to: f64, dimming: bool) -> Self {
        let reduced = Snapshot::current().text(REDUCED_MOTION).as_deref() == Some("reduce");
        let (duration, curve) = match (dimming, reduced) {
            (false, _) => (UNDIM, DECELERATE),
            (true, false) => (DIM, DIM_CURVE),
            (true, true) => (REDUCED_DIM, DIM_CURVE),
        };
        Self {
            from: perceived(from),
            to,
            started: Instant::now(),
            duration,
            curve,
        }
    }

    pub(super) fn retarget(&mut self, to: f64) {
        self.to = to;
    }

    pub(super) fn next_step(&self) -> Instant {
        Instant::now() + STEP
    }

    pub(super) fn now(&self) -> (f64, bool) {
        let progress =
            (self.started.elapsed().as_secs_f64() / self.duration.as_secs_f64()).min(1.0);
        if progress >= 1.0 {
            return (self.to, true);
        }
        let eased = bezier(self.curve, progress);
        (
            luminance(self.from + (perceived(self.to) - self.from) * eased),
            false,
        )
    }
}

fn bezier([x1, y1, x2, y2]: [f64; 4], x: f64) -> f64 {
    let at = |a: f64, b: f64, t: f64| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..32 {
        let middle = (low + high) / 2.0;
        if at(x1, x2, middle) < x {
            low = middle;
        } else {
            high = middle;
        }
    }
    at(y1, y2, (low + high) / 2.0)
}
