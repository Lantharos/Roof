use std::env;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PROGRAM: &str = "ddcutil";
const BRIGHTNESS: &str = "10";
const SETTLE: Duration = Duration::from_millis(150);
const QUICK_RETRY: Duration = Duration::from_secs(1);
const ALLOWED_FAILURES: u32 = 3;
const FIRST_BACKOFF: u64 = 10;
const LONGEST_BACKOFF: u64 = 300;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Detected {
    pub(super) bus: u32,
    pub(super) connector: Option<String>,
    pub(super) monitor: Option<String>,
    pub(super) usable: bool,
}

pub(super) fn available() -> bool {
    env::var_os("PATH")
        .is_some_and(|path| env::split_paths(&path).any(|dir| dir.join(PROGRAM).is_file()))
}

fn run(arguments: &[&str]) -> Result<String, String> {
    let output = Command::new(PROGRAM)
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(if error.is_empty() {
            format!("{PROGRAM} {} failed", arguments.join(" "))
        } else {
            error
        })
    }
}

pub(super) fn detect() -> Result<Vec<Detected>, String> {
    run(&["detect", "--terse"]).map(|output| parse_detect(&output))
}

fn parse_detect(output: &str) -> Vec<Detected> {
    let mut found: Vec<Detected> = Vec::new();
    let mut current = false;
    for line in output.lines() {
        if !line.starts_with(char::is_whitespace) {
            let heading = line.trim();
            current = heading.starts_with("Display ") || heading == "Invalid display";
            if current {
                found.push(Detected {
                    bus: u32::MAX,
                    connector: None,
                    monitor: None,
                    usable: heading != "Invalid display",
                });
            }
            continue;
        }
        let (Some(display), Some((key, value))) =
            (found.last_mut().filter(|_| current), line.split_once(':'))
        else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "I2C bus" => {
                display.bus = value
                    .rsplit('-')
                    .next()
                    .and_then(|bus| bus.parse().ok())
                    .unwrap_or(u32::MAX)
            }
            "DRM connector" | "DRM_connector" => {
                display.connector = Some(strip_card(value).to_owned());
            }
            "Monitor" => display.monitor = Some(value.to_owned()),
            _ => {}
        }
    }
    found.retain(|display| display.bus != u32::MAX);
    found
}

fn strip_card(connector: &str) -> &str {
    connector
        .strip_prefix("card")
        .and_then(|rest| rest.split_once('-'))
        .filter(|(card, _)| card.chars().all(|digit| digit.is_ascii_digit()))
        .map_or(connector, |(_, name)| name)
}

pub(super) fn read(bus: u32) -> Result<(u32, u32), String> {
    let output = run(&["--bus", &bus.to_string(), "getvcp", BRIGHTNESS, "--terse"])?;
    output
        .lines()
        .find_map(|line| {
            let mut words = line.strip_prefix("VCP 10 C ")?.split_whitespace();
            let current = words.next()?.parse().ok()?;
            let most: u32 = words.next()?.parse().ok()?;
            (most > 0).then_some((current, most))
        })
        .ok_or_else(|| format!("unexpected brightness report: {}", output.trim()))
}

pub(super) fn write(bus: u32, value: u32) -> Result<(), String> {
    run(&[
        "--bus",
        &bus.to_string(),
        "--noverify",
        "setvcp",
        BRIGHTNESS,
        &value.to_string(),
    ])
    .map(drop)
}

pub(super) struct DdcDisplay {
    pub(super) bus: u32,
    pub(super) level: f64,
    most: u32,
    written: u32,
    target: Option<u32>,
    due: Option<Instant>,
    writing: bool,
    failures: u32,
    retry_at: Option<Instant>,
}

impl DdcDisplay {
    pub(super) fn unresponsive(&self) -> bool {
        self.failures >= ALLOWED_FAILURES
    }

    pub(super) fn new(bus: u32, (current, most): (u32, u32)) -> Self {
        Self {
            bus,
            level: f64::from(current) / f64::from(most),
            most,
            written: current,
            target: None,
            due: None,
            writing: false,
            failures: 0,
            retry_at: None,
        }
    }

    pub(super) fn set(&mut self, level: f64) {
        let target = (level.clamp(0.0, 1.0) * f64::from(self.most)).round() as u32;
        self.target = (target != self.written || self.writing).then_some(target);
        if self.target.is_none() || self.due.is_some() || self.writing {
            return;
        }
        let settle = Instant::now() + SETTLE;
        self.due = Some(self.retry_at.map_or(settle, |retry| retry.max(settle)));
    }

    pub(super) fn due(&self) -> Option<Instant> {
        self.due
    }

    pub(super) fn start_write(&mut self) -> Option<u32> {
        self.due = None;
        let value = self.target.take()?;
        if value == self.written {
            return None;
        }
        self.writing = true;
        Some(value)
    }

    pub(super) fn wrote(&mut self, value: u32, result: Result<(), String>) {
        self.writing = false;
        match result {
            Ok(()) => {
                self.written = value;
                self.level = f64::from(value) / f64::from(self.most);
                self.failures = 0;
                self.retry_at = None;
            }
            Err(error) => {
                self.failures += 1;
                let retrying = self.failures < ALLOWED_FAILURES;
                let wait = if retrying {
                    QUICK_RETRY
                } else {
                    let doubled = FIRST_BACKOFF << (self.failures - ALLOWED_FAILURES).min(16);
                    Duration::from_secs(doubled.min(LONGEST_BACKOFF))
                };
                self.retry_at = Some(Instant::now() + wait);
                if retrying {
                    self.target.get_or_insert(value);
                } else {
                    eprintln!(
                        "shell: the display on I2C bus {} is not answering brightness changes, waiting {}s: {error}",
                        self.bus,
                        wait.as_secs()
                    );
                }
            }
        }
        if let Some(target) = self.target {
            self.set(f64::from(target) / f64::from(self.most));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Detected, parse_detect};

    #[test]
    fn detect_output_names_buses_connectors_and_monitors() {
        let output = "Display 1\n   I2C bus:  /dev/i2c-4\n   DRM connector:           card1-DP-2\n   Monitor:             DEL:DELL U2720Q:7XQ5\n\nInvalid display\n   I2C bus:  /dev/i2c-7\n   DRM_connector:           card1-HDMI-A-1\n   Monitor:             GSM:LG HDR 4K:\n\nPhantom display\n   I2C bus:  /dev/i2c-9\n";
        assert_eq!(
            parse_detect(output),
            vec![
                Detected {
                    bus: 4,
                    connector: Some("DP-2".into()),
                    monitor: Some("DEL:DELL U2720Q:7XQ5".into()),
                    usable: true,
                },
                Detected {
                    bus: 7,
                    connector: Some("HDMI-A-1".into()),
                    monitor: Some("GSM:LG HDR 4K:".into()),
                    usable: false,
                },
            ]
        );
    }
}
