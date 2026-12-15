use std::collections::{BTreeSet, HashMap};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Timers {
    pending: BTreeSet<(Instant, u64)>,
    deadlines: HashMap<u64, Instant>,
}

impl Timers {
    pub fn add(&mut self, id: u64, milliseconds: f64) {
        self.cancel(id);
        let at = Instant::now() + Duration::from_secs_f64(milliseconds.max(0.0) / 1000.0);
        self.pending.insert((at, id));
        self.deadlines.insert(id, at);
    }

    pub fn cancel(&mut self, id: u64) {
        if let Some(at) = self.deadlines.remove(&id) {
            self.pending.remove(&(at, id));
        }
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.pending.first().map(|&(at, _)| at)
    }

    pub fn take_due(&mut self, now: Instant) -> Vec<u64> {
        let mut due = Vec::new();
        while let Some(&(at, id)) = self.pending.first() {
            if at > now {
                break;
            }
            self.pending.pop_first();
            self.deadlines.remove(&id);
            due.push(id);
        }
        due
    }
}
