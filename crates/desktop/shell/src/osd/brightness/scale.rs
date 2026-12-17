use super::backlight::Backlight;
use super::ramp::Ramp;
use super::saved::Identity;

pub(super) const MOST_STEPS: u32 = 20;
const EPSILON: f64 = 0.001;

#[derive(Clone, Copy)]
pub(crate) enum Step {
    Set(f64),
    Up,
    Down,
    Cycle,
}

pub(super) enum Control {
    Backlight(Backlight),
    Ddc,
}

pub(super) struct Scale {
    pub(super) output: String,
    pub(super) identity: Identity,
    pub(super) value: f64,
    pub(super) steps: u32,
    pub(super) factor: f64,
    pub(super) control: Control,
    pub(super) ramp: Option<Ramp>,
}

pub(super) fn stepped(value: f64, steps: u32, step: Step) -> f64 {
    let jump = 1.0 / f64::from(steps.max(1));
    match step {
        Step::Set(level) => level.clamp(0.0, 1.0),
        Step::Up => (value + jump).min(1.0),
        Step::Down => (value - jump).max(0.0),
        Step::Cycle if (1.0 - value).abs() < EPSILON => 0.0,
        Step::Cycle => (value + jump).min(1.0),
    }
}

impl Scale {
    pub(super) fn backlight(
        output: String,
        identity: Identity,
        backlight: Backlight,
        saved: Option<f64>,
    ) -> Self {
        let value = saved.unwrap_or_else(|| backlight.relative(backlight.written()));
        Self {
            output,
            identity,
            value,
            steps: backlight.most.min(MOST_STEPS),
            factor: 1.0,
            control: Control::Backlight(backlight),
            ramp: None,
        }
    }

    pub(super) fn ddc(output: String, identity: Identity, level: f64) -> Self {
        Self {
            output,
            identity,
            value: level,
            steps: MOST_STEPS,
            factor: 1.0,
            control: Control::Ddc,
            ramp: None,
        }
    }

    pub(super) fn follow_hardware(&mut self) -> bool {
        let Control::Backlight(backlight) = &mut self.control else {
            return false;
        };
        let Some(level) = backlight.moved_elsewhere() else {
            return false;
        };
        backlight.adopt(level);
        self.ramp = None;
        self.value = backlight.relative(level);
        true
    }
}
