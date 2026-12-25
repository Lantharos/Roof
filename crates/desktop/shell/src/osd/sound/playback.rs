use std::collections::VecDeque;
use std::fs;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::subscribe::{Facility, InterestMaskSet, Operation};
use status::pulse;

const REMEMBER: Duration = Duration::from_secs(2);
const LEAD: Duration = Duration::from_millis(500);
const WAIT: Duration = Duration::from_millis(150);

pub(crate) struct Origin {
    pub(crate) pids: Vec<u32>,
    pub(crate) names: Vec<String>,
}

struct Playback {
    started: Instant,
    lineage: Vec<u32>,
    names: Vec<String>,
}

#[derive(Clone, Default)]
pub(super) struct Playbacks(Arc<Recent>);

#[derive(Default)]
struct Recent {
    playbacks: Mutex<VecDeque<Playback>>,
    started: Condvar,
}

impl Playbacks {
    pub(super) fn follow() -> Self {
        let playbacks = Self::default();
        let followed = playbacks.clone();
        thread::Builder::new()
            .name("osd-playback".into())
            .spawn(move || {
                if let Err(error) = pulse::follow(|| followed.run().is_some()) {
                    eprintln!("shell: apps' own sounds can't be followed: {error}");
                }
            })
            .expect("threads start");
        playbacks
    }

    /// Whether the app plays a sound of its own, which it gets a moment to start.
    pub(super) fn origin_plays(&self, origin: &Origin) -> bool {
        let since = Instant::now() - LEAD;
        let names: Vec<String> = origin
            .names
            .iter()
            .map(|name| name.to_lowercase())
            .collect();
        let playbacks = self.0.playbacks.lock().expect("never poisoned");
        let (_heard, waited) = self
            .0
            .started
            .wait_timeout_while(playbacks, WAIT, |playbacks| {
                !playbacks.iter().any(|playback| {
                    playback.started >= since
                        && (origin.pids.iter().any(|pid| playback.lineage.contains(pid))
                            || playback.names.iter().any(|name| names.contains(name)))
                })
            })
            .expect("never poisoned");
        !waited.timed_out()
    }

    fn run(&self) -> Option<()> {
        let (mut mainloop, mut context) = pulse::connect("Roof playback")?;
        let introspect = context.introspect();
        let playbacks = self.clone();
        context.set_subscribe_callback(Some(Box::new(move |facility, operation, index| {
            if facility != Some(Facility::SinkInput) || operation != Some(Operation::New) {
                return;
            }
            let started = Instant::now();
            let recent = playbacks.clone();
            introspect.get_sink_input_info(index, move |listed| {
                if let ListResult::Item(input) = listed {
                    let property = |key: &str| input.proplist.get_str(key);
                    let lineage = property("application.process.id")
                        .and_then(|pid| pid.parse().ok())
                        .map(lineage_of)
                        .unwrap_or_default();
                    let names = [
                        "application.id",
                        "application.process.binary",
                        "application.name",
                    ]
                    .into_iter()
                    .filter_map(property)
                    .map(|name| name.to_lowercase())
                    .collect();
                    recent.remember(Playback {
                        started,
                        lineage,
                        names,
                    });
                }
            });
        })));
        context.subscribe(InterestMaskSet::SINK_INPUT, |_| {});
        pulse::run(&mut mainloop, &context);
        Some(())
    }

    fn remember(&self, playback: Playback) {
        let mut recent = self.0.playbacks.lock().expect("never poisoned");
        while recent
            .front()
            .is_some_and(|oldest| playback.started.duration_since(oldest.started) > REMEMBER)
        {
            recent.pop_front();
        }
        recent.push_back(playback);
        self.0.started.notify_all();
    }
}

fn parent_of(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (_, after_name) = stat.rsplit_once(')')?;
    after_name.split_whitespace().nth(1)?.parse().ok()
}

fn lineage_of(pid: u32) -> Vec<u32> {
    std::iter::successors(Some(pid), |&current| parent_of(current))
        .take_while(|&pid| pid > 1)
        .collect()
}
