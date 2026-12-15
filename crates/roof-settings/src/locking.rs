use std::time::Duration;

use gvdb::read::File;

use crate::Watcher;

const IDLE_DELAY: &str = "/org/gnome/desktop/session/idle-delay";
const LOCK_ENABLED: &str = "/org/gnome/desktop/screensaver/lock-enabled";
const LOCK_DELAY: &str = "/org/gnome/desktop/screensaver/lock-delay";
const DEFAULT_IDLE: u32 = 300;
const SHORTEST_GRACE: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locking {
    pub enabled: bool,
    pub idle: Option<Duration>,
    pub grace: Duration,
}

impl Watcher {
    pub fn locking(&self) -> Locking {
        let read = |file: &File| {
            let table = file.hash_table().ok()?;
            let idle = table.get::<u32>(IDLE_DELAY).unwrap_or(DEFAULT_IDLE);
            let grace = table
                .get::<u32>(LOCK_DELAY)
                .unwrap_or(0)
                .max(SHORTEST_GRACE);
            Some(Locking::new(
                table.get::<bool>(LOCK_ENABLED).unwrap_or(true),
                idle,
                grace,
            ))
        };
        File::from_file(&self.database)
            .ok()
            .and_then(|file| read(&file))
            .unwrap_or_else(|| Locking::new(true, DEFAULT_IDLE, SHORTEST_GRACE))
    }
}

impl Locking {
    fn new(enabled: bool, idle: u32, grace: u32) -> Self {
        Self {
            enabled,
            idle: (idle > 0).then(|| Duration::from_secs(u64::from(idle))),
            grace: Duration::from_secs(u64::from(grace)),
        }
    }
}
