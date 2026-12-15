use std::time::{Duration, Instant};

pub const SHOW: Duration = Duration::from_millis(400);
pub const CROSSFADE: Duration = Duration::from_millis(1000);
const GENTLE: [f64; 4] = [0.3333, 0.6667, 0.6667, 1.0];

#[derive(Clone, Copy)]
pub struct Fade {
    from: f64,
    to: f64,
    start: Instant,
    length: Duration,
}

impl Fade {
    pub fn new(from: f64, to: f64, length: Duration) -> Self {
        Self {
            from,
            to,
            start: Instant::now(),
            length,
        }
    }

    pub fn from_here(&self, to: f64, length: Duration) -> Self {
        Self::new(self.at(Instant::now()), to, length)
    }

    pub fn at(&self, now: Instant) -> f64 {
        let progress = (now.saturating_duration_since(self.start).as_secs_f64()
            / self.length.as_secs_f64())
        .min(1.0);
        self.from + (self.to - self.from) * gentle(progress)
    }

    pub fn ends(&self) -> Instant {
        self.start + self.length
    }

    pub fn done(&self, now: Instant) -> bool {
        now >= self.ends()
    }

    pub fn target(&self) -> f64 {
        self.to
    }
}

fn bezier(t: f64, first: f64, second: f64) -> f64 {
    let rest = 1.0 - t;
    3.0 * rest * rest * t * first + 3.0 * rest * t * t * second + t * t * t
}

fn gentle(x: f64) -> f64 {
    let [x1, y1, x2, y2] = GENTLE;
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..32 {
        let middle = (low + high) / 2.0;
        if bezier(middle, x1, x2) < x {
            low = middle;
        } else {
            high = middle;
        }
    }
    bezier((low + high) / 2.0, y1, y2)
}
