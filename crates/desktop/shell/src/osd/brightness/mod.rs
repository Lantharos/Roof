mod backlight;
mod ddc;
mod detection;
mod light;
mod ramp;
mod saved;
mod scale;
mod service;

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use feeds::outbox::Outbox;
use settings::Snapshot;
use status::bus;
use zbus::Connection;

use crate::osd::notice::{Notice, Osd};
use ddc::DdcDisplay;
use detection::{Detection, Reading};
use light::Ambient;
pub(crate) use light::Light;
use ramp::Ramp;
use saved::Identity;
pub(crate) use scale::Step;
use scale::{Control, MOST_STEPS, Scale, stepped};
use service::Service;

const SAVE_DELAY: Duration = Duration::from_millis(300);
const IDLE_DIM: &str = "/com/lantharos/luft/power/idle-dim";
const IDLE_BRIGHTNESS: &str = "/com/lantharos/luft/power/idle-brightness";
const DEFAULT_IDLE_BRIGHTNESS: i32 = 30;
const SCALING_FLOOR: f64 = 0.01;

pub(crate) enum Brightness {
    Outputs(Vec<String>),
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

struct Displays {
    service: Service,
    unsupported: Vec<String>,
    unresponsive: Vec<String>,
    osd: Osd,
    outbox: Outbox,
    system: Connection,
    sender: Sender<Brightness>,
    outputs: Vec<String>,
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
    let service = Service::start(sender.clone());
    let answers = sender.clone();
    light::follow(sender.clone());
    thread::Builder::new()
        .name("osd-brightness".into())
        .spawn(move || match zbus::block_on(bus::system()) {
            Ok(system) => Displays::new(service, osd, outbox, system, answers).run(&received),
            Err(error) => eprintln!("shell: the brightness can't be changed: {error}"),
        })?;
    Ok(sender)
}

impl Displays {
    fn new(
        service: Service,
        osd: Osd,
        outbox: Outbox,
        system: Connection,
        sender: Sender<Brightness>,
    ) -> Self {
        Self {
            service,
            unresponsive: Vec::new(),
            unsupported: Vec::new(),
            osd,
            outbox,
            system,
            sender,
            outputs: Vec::new(),
            scales: Vec::new(),
            global: None,
            ddc: HashMap::new(),
            detection: Detection::default(),
            dimmed: false,
            dim_applied: false,
            save_due: None,
            ambient: Ambient::new(),
        }
    }

    fn run(&mut self, received: &Receiver<Brightness>) {
        loop {
            let asked = match self.deadline() {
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
                self.handle(asked);
            }
            self.run_due();
        }
    }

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

    fn rebuild(&mut self) {
        let mut kept = std::mem::take(&mut self.scales);
        for output in &self.outputs {
            let reused = kept.iter().position(|scale| {
                &scale.output == output
                    && match scale.control {
                        Control::Backlight(_) => true,
                        Control::Ddc => self.ddc.contains_key(output),
                    }
            });
            if let Some(index) = reused {
                self.scales.push(kept.swap_remove(index));
                continue;
            }
            let identity = Identity::of(output);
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
