use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant};

use super::ddc::DdcDisplay;
use super::saved::Identity;
use super::scale::Control;
use super::{Brightness, Displays, backlight, ddc};

const DETECT_DELAY: Duration = Duration::from_millis(1500);
const DETECT_RETRIES: [u64; 3] = [10, 60, 300];

pub(super) type Reading = (String, u32, Result<(u32, u32), String>);

#[derive(Default)]
pub(super) struct Detection {
    generation: u64,
    pub(super) due: Option<Instant>,
    retry: usize,
}

impl Displays {
    fn without_backlight(&self) -> Vec<String> {
        self.outputs
            .iter()
            .filter(|output| {
                !self.scales.iter().any(|scale| {
                    &scale.output == *output && matches!(scale.control, Control::Backlight(_))
                })
            })
            .filter(|output| !backlight::internal(output) || backlight::find(output).is_none())
            .cloned()
            .collect()
    }

    pub(super) fn detect_later(&mut self, retry: usize) {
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

    pub(super) fn run_detection(&self) {
        let wanted: Vec<(String, String)> = self
            .without_backlight()
            .into_iter()
            .map(|output| {
                let monitor = Identity::of(&output).ddc_name();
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

    pub(super) fn detected(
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
}
