use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::os::fd::{AsFd, OwnedFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use async_executor::Task;
use event_listener::Event;
use i18n::t;
use luft_identity::caller::pid_of;

use super::callers::Caller;
use super::lifetime;
use super::processes::{process_unit, stat_of, unit_name};
use super::scopes::Scopes;
use crate::L10N;
use crate::errors::{Answer, PeekError};
use crate::tasks;

const FIRST_LETTERS: &[u8] = b"abcdefghijkmnpqrstuvwxyz";
const LETTERS: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
const HANDLE_LENGTH: usize = 10;

fn random_handle() -> String {
    let mut bytes = [0u8; HANDLE_LENGTH];
    File::open("/dev/urandom")
        .and_then(|mut random| random.read_exact(&mut bytes))
        .expect("the kernel hands out random bytes");
    bytes
        .iter()
        .enumerate()
        .map(|(index, byte)| {
            let letters = if index == 0 { FIRST_LETTERS } else { LETTERS };
            char::from(letters[usize::from(*byte) % letters.len()])
        })
        .collect()
}

/// A program peek run started and moved into a scope of its own.
pub(crate) struct Launch {
    pub(crate) handle: String,
    pub(crate) unit: String,
    pub(crate) owner: Caller,
    started: u64,
    gone: AtomicBool,
    pub(crate) ended: Event,
}

impl Launch {
    pub(crate) async fn gone(&self) {
        loop {
            let ended = self.ended.listen();
            if self.gone.load(Ordering::Relaxed) {
                return;
            }
            ended.await;
        }
    }
}

type Followed = (Arc<Launch>, Task<()>);

#[derive(Default)]
pub(crate) struct Launches {
    launches: Mutex<HashMap<String, Followed>>,
    scopes: Scopes,
}

impl Launches {
    fn launches(&self) -> MutexGuard<'_, HashMap<String, Followed>> {
        self.launches.lock().expect("never poisoned")
    }

    pub(crate) fn owner_of(&self, unit: &str) -> Option<Caller> {
        self.launches()
            .get(unit)
            .map(|(launch, _)| launch.owner.clone())
    }

    pub(crate) fn launch_of(&self, pid: u32) -> Option<Arc<Launch>> {
        let unit = process_unit(pid)?;
        let launch = self.launches().get(&unit)?.0.clone();
        (stat_of(pid)?.started >= launch.started).then_some(launch)
    }

    pub(crate) async fn launch(
        self: &Arc<Self>,
        owner: Caller,
        owner_process: &OwnedFd,
        program: &OwnedFd,
    ) -> Answer<Arc<Launch>> {
        let pid = pid_of(program.as_fd());
        let owner_pid = pid_of(owner_process.as_fd());
        let (Some(pid), Some(owner_pid)) = (pid, owner_pid) else {
            return Err(PeekError::Denied(t!(
                L10N,
                "peek-error-launch-not-started-by-peek"
            )));
        };
        if stat_of(pid).map(|stat| stat.parent) != Some(owner_pid) {
            return Err(PeekError::Denied(t!(
                L10N,
                "peek-error-launch-not-started-by-peek"
            )));
        }
        let name = format!("peek-{pid}.scope");
        self.scopes.start(&name, program).await?;
        let unit = process_unit(pid);
        let started = stat_of(pid).map(|stat| stat.started);
        let (Some(unit), Some(started)) = (unit, started) else {
            return Err(PeekError::Failed(t!(
                L10N,
                "peek-error-ended-while-starting"
            )));
        };
        if pid_of(program.as_fd()) != Some(pid) || unit_name(&unit) != name {
            return Err(PeekError::Failed(t!(
                L10N,
                "peek-error-ended-while-starting"
            )));
        }
        let launch = Arc::new(Launch {
            handle: random_handle(),
            unit: unit.clone(),
            owner,
            started,
            gone: AtomicBool::new(false),
            ended: Event::new(),
        });
        let launches = Arc::downgrade(self);
        let watched = launch.clone();
        let watch = tasks::spawn(Self::follow(launches, watched));
        self.launches().insert(unit, (launch.clone(), watch));
        Ok(launch)
    }

    async fn follow(launches: Weak<Self>, launch: Arc<Launch>) {
        lifetime::ended(launch.unit.clone()).await;
        launch.gone.store(true, Ordering::Relaxed);
        launch.ended.notify(usize::MAX);
        if let Some(launches) = launches.upgrade() {
            launches.launches().remove(&launch.unit);
        }
    }

    pub(crate) fn by_handle(&self, handle: &str, caller: &Caller) -> Answer<Arc<Launch>> {
        self.launches()
            .values()
            .map(|(launch, _)| launch)
            .find(|launch| launch.handle == handle && launch.owner == *caller)
            .cloned()
            .ok_or_else(|| {
                PeekError::NotFound(t!(L10N, "peek-error-unknown-handle", handle = handle))
            })
    }

    pub(crate) async fn stop(&self, launch: &Launch) -> Answer<()> {
        self.scopes.stop(unit_name(&launch.unit)).await
    }
}
