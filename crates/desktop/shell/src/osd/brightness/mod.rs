mod ambient;
mod backlight;
mod ddc;
mod light;
mod ramp;
mod saved;
mod scale;
mod service;
mod session;

use std::collections::HashMap;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use feeds::outbox::Outbox;
use settings::Snapshot;
use zbus::Connection;

use crate::osd::notice::{Notice, Osd};
use ambient::Ambient;
use ddc::DdcDisplay;
pub(crate) use light::Light;
use ramp::Ramp;
use saved::Identity;
pub(crate) use scale::Step;
use scale::{Control, MOST_STEPS, Scale, stepped};

const DETECT_DELAY: Duration = Duration::from_millis(1500);
const DETECT_RETRIES: [u64; 3] = [10, 60, 300];
const SAVE_DELAY: Duration = Duration::from_millis(300);
const IDLE_DIM: &str = "/com/lantharos/kestrel/power/idle-dim";
const IDLE_BRIGHTNESS: &str = "/com/lantharos/kestrel/power/idle-brightness";
const DEFAULT_IDLE_BRIGHTNESS: i32 = 30;
const SCALING_FLOOR: f64 = 0.01;

type Reading = (String, u32, Result<(u32, u32), String>);

pub(crate) struct Shown {
    pub(crate) name: String,
    pub(crate) color_mode: String,
}

pub(crate) enum Brightness {
    Outputs(Vec<Shown>),
    Step(Step, Option<String>),
    Dimmed(bool),
    Light(Light),
    Detected {
        generation: u64,
        found: Vec<Reading>,
        unanswered: bool,
        unsupported: Vec<String>,
    },
    Wrote {
        bus: u32,
        value: u32,
        result: Result<(), String>,
    },
}

#[derive(Default)]
struct Detection {
    generation: u64,
    due: Option<Instant>,
    retry: usize,
}

struct Displays {
    service: service::Service,
    unsupported: Vec<String>,
    unresponsive: Vec<String>,
    osd: Osd,
    outbox: Outbox,
    system: Connection,
    sender: Sender<Brightness>,
    outputs: Vec<Shown>,
    scales: Vec<Scale>,
    global: Option<(f64, u32)>,
    ddc: HashMap<String, DdcDisplay>,
    detection: Detection,
    dimmed: bool,
    dim_applied: bool,
    save_due: Option<Instant>,
    ambient: Ambient,
}

pub(crate) fn start(osd: Osd, outbox: Outbox) -> Result<Sender<Brightness>, adler::Error> {
    let (sender, received) = mpsc::channel();
    let system = zbus::block_on(Connection::system())?;
    let mut displays = Displays {
        service: service::Service::start(sender.clone())?,
        unresponsive: Vec::new(),
        unsupported: Vec::new(),
        osd,
        outbox,
        system,
        sender: sender.clone(),
        outputs: Vec::new(),
        scales: Vec::new(),
        global: None,
        ddc: HashMap::new(),
        detection: Detection::default(),
        dimmed: false,
        dim_applied: false,
        save_due: None,
        ambient: Ambient::new(),
    };
    light::follow(sender.clone());
    thread::Builder::new()
        .name("osd-brightness".into())
        .spawn(move || {
            loop {
                let asked = match displays.deadline() {
                    Some(at) => {
                        match received.recv_timeout(at.saturating_duration_since(Instant::now())) {
                            Ok(asked) => Some(asked),
                            Err(RecvTimeoutError::Timeout) => None,
                            Err(RecvTimeoutError::Disconnected) => return,
                        }
                    }
                    None => match received.recv() {
                        Ok(asked) => Some(asked),
                        Err(_) => return,
                    },
                };
                if let Some(asked) = asked {
                    displays.handle(asked);
                }
                displays.run_due();
            }
        })?;
    Ok(sender)
}

impl Displays {
    fn deadline(&self) -> Option<Instant> {
        let ramps = self
            .scales
            .iter()
            .filter_map(|scale| Some(scale.ramp.as_ref()?.next_step()));
        let writes = self.ddc.values().filter_map(DdcDisplay::due);
        ramps
            .chain(writes)
            .chain(self.detection.due)
            .chain(self.save_due)
            .min()
    }

    fn handle(&mut self, asked: Brightness) {
        match asked {
            Brightness::Outputs(outputs) => {
                self.outputs = outputs;
                self.unsupported.clear();
                self.unresponsive.clear();
                self.detect_later(0);
                self.rebuild();
            }
            Brightness::Step(step, output) => self.step(step, output),
            Brightness::Dimmed(dimmed) => {
                let settings = Snapshot::current();
                if dimmed && !settings.flag(IDLE_DIM, true) {
                    return;
                }
                self.dimmed = dimmed;
                self.ambient.recalibrate();
                self.apply();
            }
            Brightness::Light(light) => {
                let moved = self.ambient.changed(light);
                if moved | self.claim_light() {
                    self.apply();
                }
            }
            Brightness::Detected {
                generation,
                found,
                unanswered,
                unsupported,
            } => self.detected(generation, found, unanswered, unsupported),
            Brightness::Wrote { bus, value, result } => {
                if let Some(display) = self.ddc.values_mut().find(|display| display.bus == bus) {
                    let was = display.unresponsive();
                    display.wrote(value, result);
                    if was != display.unresponsive() {
                        self.report_levels();
                    }
                }
            }
        }
    }

    fn run_due(&mut self) {
        let now = Instant::now();
        for scale in &mut self.scales {
            let (Some(ramp), Control::Backlight(backlight)) = (&scale.ramp, &mut scale.control)
            else {
                continue;
            };
            let (brightness, finished) = ramp.now();
            backlight.set(&self.system, brightness);
            if finished {
                scale.ramp = None;
            }
        }
        for display in self.ddc.values_mut() {
            if display.due().is_some_and(|due| due <= now)
                && let Some(value) = display.start_write()
            {
                let (bus, sender) = (display.bus, self.sender.clone());
                thread::spawn(move || {
                    let result = ddc::write(bus, value);
                    let _ = sender.send(Brightness::Wrote { bus, value, result });
                });
            }
        }
        if self.detection.due.is_some_and(|due| due <= now) {
            self.detection.due = None;
            self.run_detection();
        }
        if self.save_due.is_some_and(|due| due <= now) {
            self.save_due = None;
            let current: Vec<(Identity, f64)> = self
                .scales
                .iter()
                .map(|scale| (scale.identity.clone(), scale.value))
                .collect();
            saved::save(&current);
        }
    }

    fn without_backlight(&self) -> Vec<String> {
        self.outputs
            .iter()
            .map(|output| &output.name)
            .filter(|output| {
                !self.scales.iter().any(|scale| {
                    &scale.output == *output && matches!(scale.control, Control::Backlight(_))
                })
            })
            .filter(|output| !backlight::internal(output) || backlight::find(output).is_none())
            .cloned()
            .collect()
    }

    fn detect_later(&mut self, retry: usize) {
        self.detection.generation += 1;
        self.detection.retry = retry;
        let wanted = !self.without_backlight().is_empty() && ddc::available();
        self.detection.due = wanted.then(|| {
            let delay = match retry {
                0 => DETECT_DELAY,
                _ => Duration::from_secs(DETECT_RETRIES[retry - 1]),
            };
            Instant::now() + delay
        });
        if !wanted && !self.ddc.is_empty() {
            self.ddc.clear();
            self.rebuild();
        }
    }

    fn run_detection(&self) {
        let wanted: Vec<(String, String)> = self
            .without_backlight()
            .into_iter()
            .map(|output| {
                let monitor = Identity::of(&output, "").ddc_name();
                (output, monitor)
            })
            .collect();
        let known: HashMap<String, u32> = self
            .ddc
            .iter()
            .map(|(output, display)| (output.clone(), display.bus))
            .collect();
        let (generation, sender) = (self.detection.generation, self.sender.clone());
        thread::spawn(move || {
            let detected = match ddc::detect() {
                Ok(detected) => detected,
                Err(error) => {
                    eprintln!("shell: ddcutil couldn't look for displays: {error}");
                    Vec::new()
                }
            };
            let mut found = Vec::new();
            let mut unanswered = false;
            let mut unsupported = Vec::new();
            for (output, monitor) in wanted {
                let matched = detected
                    .iter()
                    .find(|display| display.usable && display.connector.as_deref() == Some(&output))
                    .or_else(|| {
                        detected.iter().find(|display| {
                            display.usable && display.monitor.as_deref() == Some(&monitor)
                        })
                    });
                let Some(matched) = matched else {
                    if detected.iter().any(|d| {
                        d.connector.as_deref() == Some(&output)
                            || d.monitor.as_deref() == Some(&monitor)
                    }) {
                        unsupported.push(output);
                    }
                    continue;
                };
                let reading = if known.get(&output) == Some(&matched.bus) {
                    Ok((0, 0))
                } else {
                    ddc::read(matched.bus)
                };
                unanswered |= reading.is_err();
                found.push((output, matched.bus, reading));
            }
            let _ = sender.send(Brightness::Detected {
                generation,
                found,
                unanswered,
                unsupported,
            });
        });
    }

    fn detected(
        &mut self,
        generation: u64,
        found: Vec<Reading>,
        unanswered: bool,
        unsupported: Vec<String>,
    ) {
        if generation != self.detection.generation {
            return;
        }
        self.unsupported = unsupported;
        self.unresponsive.clear();
        let mut known = std::mem::take(&mut self.ddc);
        for (output, bus, reading) in found {
            match (known.remove(&output), reading) {
                (Some(display), _) if display.bus == bus => {
                    self.ddc.insert(output, display);
                }
                (_, Ok(reading)) if reading.1 > 0 => {
                    self.ddc.insert(output, DdcDisplay::new(bus, reading));
                }
                _ => self.unresponsive.push(output),
            }
        }
        self.rebuild();
        let retry = self.detection.retry;
        if unanswered && retry < DETECT_RETRIES.len() {
            self.detect_later(retry + 1);
        }
    }

    fn rebuild(&mut self) {
        let mut kept = std::mem::take(&mut self.scales);
        for Shown {
            name: output,
            color_mode,
        } in &self.outputs
        {
            let reused = kept.iter().position(|scale| {
                &scale.output == output
                    && scale.identity.color_mode == *color_mode
                    && match scale.control {
                        Control::Backlight(_) => true,
                        Control::Ddc => self.ddc.contains_key(output),
                    }
            });
            if let Some(index) = reused {
                self.scales.push(kept.swap_remove(index));
                continue;
            }
            let identity = Identity::of(output, color_mode);
            if backlight::internal(output)
                && let Some(found) = backlight::find(output)
            {
                let saved = saved::saved(&identity);
                self.scales
                    .push(Scale::backlight(output.clone(), identity, found, saved));
            } else if let Some(display) = self.ddc.get(output) {
                self.scales
                    .push(Scale::ddc(output.clone(), identity, display.level));
            }
        }
        self.global = match (self.scales.is_empty(), self.global) {
            (true, _) => None,
            (false, Some(global)) => Some(global),
            (false, None) => {
                let steps = self
                    .scales
                    .iter()
                    .map(|scale| scale.steps)
                    .max()
                    .unwrap_or(MOST_STEPS);
                Some((1.0, steps.min(MOST_STEPS)))
            }
        };
        self.rescale();
        self.claim_light();
        self.apply();
        self.publish();
    }

    fn publish(&self) {
        self.report_levels();
        let levels = self
            .scales
            .iter()
            .map(|scale| serde_json::json!({"output": scale.output, "level": scale.value}))
            .collect::<Vec<_>>();
        self.outbox.send(
            "brightness",
            serde_json::json!({
                "level": self.global.map(|(level, _)| level),
                "displays": levels,
            })
            .to_string(),
        );
    }

    fn claim_light(&mut self) -> bool {
        self.ambient.claim(&self.system, !self.scales.is_empty())
    }

    fn rescale(&mut self) {
        let most = self
            .scales
            .iter()
            .map(|scale| scale.value)
            .fold(0.0, f64::max);
        if most > SCALING_FLOOR {
            for scale in &mut self.scales {
                scale.factor = scale.value / most;
            }
        }
        if let Some((value, _)) = &mut self.global {
            *value = most;
        }
    }

    fn step(&mut self, step: Step, output: Option<String>) {
        let Some((global, steps)) = self.global else {
            return;
        };
        let mut moved = false;
        for scale in &mut self.scales {
            moved |= scale.follow_hardware();
        }
        if moved {
            self.dimmed = false;
            self.rescale();
        }
        let shown: Vec<(String, f64)> = match &output {
            None => {
                let (global, _) = self.global.unwrap_or((global, steps));
                let value = stepped(global, steps, step);
                self.global = Some((value, steps));
                for scale in &mut self.scales {
                    scale.value = (value * scale.factor).clamp(0.0, 1.0);
                }
                self.scales
                    .iter()
                    .map(|scale| (scale.output.clone(), scale.value))
                    .collect()
            }
            Some(output) => {
                let Some(scale) = self.scales.iter_mut().find(|scale| &scale.output == output)
                else {
                    return;
                };
                scale.value = stepped(scale.value, scale.steps, step);
                let shown = vec![(scale.output.clone(), scale.value)];
                self.rescale();
                shown
            }
        };
        self.ambient.recalibrate();
        self.apply();
        self.save_due = Some(Instant::now() + SAVE_DELAY);
        self.publish();
        if matches!(step, Step::Set(_)) {
            return;
        }
        self.osd.show(Notice {
            levels: Some(shown),
            max: Some(1.0),
            ..Notice::icon("display-brightness")
        });
    }

    fn apply(&mut self) {
        let transition = self.dimmed != self.dim_applied;
        self.dim_applied = self.dimmed;
        let idle = f64::from(Snapshot::current().integer(IDLE_BRIGHTNESS, DEFAULT_IDLE_BRIGHTNESS))
            / 100.0;
        for scale in &mut self.scales {
            let value = self.ambient.adjust(scale.value);
            match &mut scale.control {
                Control::Backlight(backlight) => {
                    let wanted = if self.dimmed { idle.min(value) } else { value };
                    if transition && backlight.absolute(wanted) != backlight.written() {
                        let from = backlight.relative(backlight.written());
                        scale.ramp = Some(Ramp::new(from, wanted, self.dimmed));
                    } else if let Some(ramp) = scale.ramp.as_mut().filter(|_| !transition) {
                        ramp.retarget(wanted);
                    } else {
                        scale.ramp = None;
                        backlight.set(&self.system, wanted);
                    }
                }
                Control::Ddc => {
                    if let Some(display) = self.ddc.get_mut(&scale.output) {
                        display.set(value);
                    }
                }
            }
        }
    }
}
