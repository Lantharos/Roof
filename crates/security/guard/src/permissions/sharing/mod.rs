mod remembered;
mod service;

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use remembered::Grant;

pub(crate) use service::{PATH, Service, announce, follow_owners, follow_stored};

pub(crate) const WINDOWS_RECORD: &str = "windows-record";
const STORED: &str = "window-capture:";

#[derive(Clone, PartialEq)]
pub(crate) enum Stop {
    Recording(u64),
    Portal(String),
}

struct Use {
    app: String,
    kind: String,
    since: i64,
    remembered: Option<String>,
    stop: Stop,
}

pub(crate) struct Listed {
    pub(crate) id: String,
    pub(crate) app: String,
    pub(crate) kind: String,
    pub(crate) since: i64,
    pub(crate) remembered: bool,
    pub(crate) active: bool,
}

#[derive(Default)]
struct Shared {
    grants: Vec<Grant>,
    stored: HashMap<String, i64>,
    uses: Vec<(String, Use)>,
    serial: u64,
}

/// What apps share or record now, and the choices that let them do it
/// again without asking: remembered screen sharing, and the apps the
/// permission store lets record windows.
pub(crate) struct Sharing(Mutex<Shared>);

pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
}

fn random_id() -> String {
    let mut bytes = [0u8; 16];
    File::open("/dev/urandom")
        .and_then(|mut random| random.read_exact(&mut bytes))
        .expect("the kernel hands out random bytes");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(crate) fn window_capture_grant(app: &str) -> String {
    format!("{STORED}{app}")
}

fn covers(granted: &str, requested: &str) -> bool {
    granted == requested
        || matches!(
            (granted, requested),
            ("windows-use", "windows-see" | "windows-private") | ("windows-see", "windows-private")
        )
}

impl Sharing {
    pub(crate) fn new() -> Self {
        Self(Mutex::new(Shared {
            grants: remembered::load(),
            ..Shared::default()
        }))
    }

    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.0.lock().expect("never poisoned")
    }

    pub(crate) fn begin(
        &self,
        app: &str,
        kind: &str,
        remembered: Option<String>,
        stop: Stop,
    ) -> String {
        let mut shared = self.shared();
        shared.serial += 1;
        let id = format!("live-{}", shared.serial);
        let used = Use {
            app: app.to_owned(),
            kind: kind.to_owned(),
            since: now(),
            remembered,
            stop,
        };
        shared.uses.push((id.clone(), used));
        id
    }

    pub(crate) fn end(&self, id: &str) -> bool {
        let mut shared = self.shared();
        let before = shared.uses.len();
        shared.uses.retain(|(used, _)| used != id);
        shared.uses.len() != before
    }

    pub(crate) fn left(&self, owner: &str) -> bool {
        let gone = Stop::Portal(owner.to_owned());
        let mut shared = self.shared();
        let before = shared.uses.len();
        shared.uses.retain(|(_, used)| used.stop != gone);
        shared.uses.len() != before
    }

    pub(crate) fn remember(&self, app: &str, kind: &str, revision: &str) -> String {
        let mut shared = self.shared();
        let id = random_id();
        shared.grants.push(Grant {
            revision: revision.to_owned(),
            id: id.clone(),
            app: app.to_owned(),
            kind: kind.to_owned(),
            since: now(),
        });
        remembered::save(&shared.grants);
        id
    }

    pub(crate) fn remembered(&self, app: &str, kind: &str, revision: &str) -> Option<String> {
        self.shared()
            .grants
            .iter()
            .find(|grant| {
                grant.app == app && covers(&grant.kind, kind) && grant.revision == revision
            })
            .map(|grant| grant.id.clone())
    }

    pub(crate) fn remembers(&self, id: &str, app: &str, kind: &str) -> bool {
        self.shared()
            .grants
            .iter()
            .any(|grant| grant.id == id && grant.app == app && covers(&grant.kind, kind))
    }

    /// Forgets a remembered choice, and gives back the app whose stored
    /// window recording permission has to go from the permission store.
    pub(crate) fn forget(&self, id: &str) -> Option<String> {
        if let Some(app) = id.strip_prefix(STORED) {
            return Some(app.to_owned());
        }
        let mut shared = self.shared();
        let before = shared.grants.len();
        shared.grants.retain(|grant| grant.id != id);
        if shared.grants.len() != before {
            remembered::save(&shared.grants);
        }
        None
    }

    /// The uses a revoked choice or use ends.
    pub(crate) fn stops(&self, id: &str) -> Vec<(String, Stop)> {
        self.shared()
            .uses
            .iter()
            .filter(|(used, details)| used == id || details.remembered.as_deref() == Some(id))
            .map(|(used, details)| (used.clone(), details.stop.clone()))
            .collect()
    }

    pub(crate) fn follow_stored(&self, stored: HashMap<String, i64>) -> Vec<(String, Stop)> {
        let mut shared = self.shared();
        shared.stored = stored;
        shared
            .uses
            .iter()
            .filter(|(_, used)| {
                used.kind == WINDOWS_RECORD
                    && !used.app.is_empty()
                    && !shared.stored.contains_key(&used.app)
            })
            .map(|(id, used)| (id.clone(), used.stop.clone()))
            .collect()
    }

    pub(crate) fn uses(&self) -> Vec<Listed> {
        self.shared()
            .uses
            .iter()
            .map(|(id, used)| Listed {
                id: id.clone(),
                app: used.app.clone(),
                kind: used.kind.clone(),
                since: used.since,
                remembered: used.remembered.is_some(),
                active: true,
            })
            .collect()
    }

    pub(crate) fn list(&self) -> Vec<Listed> {
        let shared = self.shared();
        let stored = shared.stored.iter().map(|(app, since)| Grant {
            revision: String::new(),
            id: window_capture_grant(app),
            app: app.clone(),
            kind: WINDOWS_RECORD.to_owned(),
            since: *since,
        });
        let remembered: Vec<Grant> = shared.grants.iter().cloned().chain(stored).collect();
        let in_use = |grant: &Grant| {
            shared
                .uses
                .iter()
                .any(|(_, used)| used.remembered.as_deref() == Some(grant.id.as_str()))
        };
        let listed_remembered = remembered.iter().map(|grant| Listed {
            id: grant.id.clone(),
            app: grant.app.clone(),
            kind: grant.kind.clone(),
            since: grant.since,
            remembered: true,
            active: in_use(grant),
        });
        let live = shared
            .uses
            .iter()
            .filter(|(_, used)| {
                !remembered
                    .iter()
                    .any(|grant| used.remembered.as_deref() == Some(grant.id.as_str()))
            })
            .map(|(id, used)| Listed {
                id: id.clone(),
                app: used.app.clone(),
                kind: used.kind.clone(),
                since: used.since,
                remembered: false,
                active: true,
            });
        listed_remembered.chain(live).collect()
    }
}
