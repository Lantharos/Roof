use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use async_executor::Task;
use async_lock::OnceCell;
use i18n::t;
use zbus::Connection;

use super::callers::Caller;
use super::launches::Launches;
use super::prompt::{self, Reply};
use super::{Level, lifetime, sharing};
use crate::L10N;
use crate::errors::{Answer, PeekError};
use crate::tasks;

struct Grant {
    level: Level,
    shared: Option<String>,
    _watch: Task<()>,
}

type Key = (String, Level);

/// What the person allowed each program to do with their windows, until
/// it quits, and what they declined.
pub(crate) struct WindowAccess {
    pub(crate) launches: Arc<Launches>,
    grants: Mutex<HashMap<String, Grant>>,
    asking: Mutex<HashMap<Key, Arc<OnceCell<bool>>>>,
    declined: Mutex<HashMap<Key, Task<()>>>,
    prompting: async_lock::Mutex<()>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().expect("never poisoned")
}

impl WindowAccess {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            launches: Arc::default(),
            grants: Mutex::default(),
            asking: Mutex::default(),
            declined: Mutex::default(),
            prompting: async_lock::Mutex::new(()),
        })
    }

    pub(crate) fn held(&self, caller: &Caller, pid: Option<u32>) -> Option<Level> {
        let launched = pid
            .and_then(|pid| self.launches.launch_of(pid))
            .is_some_and(|launch| launch.owner == *caller);
        if launched {
            return Some(Level::Use);
        }
        locked(&self.grants)
            .get(&caller.unit)
            .map(|grant| grant.level)
    }

    pub(crate) async fn require(
        self: &Arc<Self>,
        caller: &Caller,
        pid: Option<u32>,
        level: Level,
        connection: &Connection,
    ) -> Answer<()> {
        if self.held(caller, pid).is_some_and(|held| held >= level) {
            return Ok(());
        }
        let declined = locked(&self.declined)
            .keys()
            .any(|(unit, declined)| *unit == caller.unit && *declined <= level);
        if declined {
            return Err(PeekError::Denied(t!(
                L10N,
                "peek-error-declined-until-quit"
            )));
        }
        let key = (caller.unit.clone(), level);
        let asking = locked(&self.asking).entry(key.clone()).or_default().clone();
        let allowed = asking
            .get_or_try_init(|| self.ask(caller, level, connection))
            .await
            .copied();
        locked(&self.asking).remove(&key);
        match allowed? {
            true => Ok(()),
            false => Err(PeekError::Denied(t!(L10N, "peek-error-not-allowed"))),
        }
    }

    async fn ask(
        self: &Arc<Self>,
        caller: &Caller,
        level: Level,
        connection: &Connection,
    ) -> Answer<bool> {
        let _turn = self.prompting.lock().await;
        if self.held(caller, None).is_some_and(|held| held >= level) {
            return Ok(true);
        }
        let reply = prompt::ask(connection, level).await?;
        match reply {
            Reply::UntilQuit => self.grant(caller, level, connection).await,
            Reply::Deny => self.decline(caller, level),
            Reply::Once => {}
        }
        Ok(reply != Reply::Deny)
    }

    fn decline(self: &Arc<Self>, caller: &Caller, level: Level) {
        let key = (caller.unit.clone(), level);
        let access = Arc::downgrade(self);
        let forgotten = key.clone();
        let watch = tasks::spawn(async move {
            lifetime::ended(forgotten.0.clone()).await;
            if let Some(access) = access.upgrade() {
                locked(&access.declined).remove(&forgotten);
            }
        });
        locked(&self.declined).insert(key, watch);
    }

    async fn grant(self: &Arc<Self>, caller: &Caller, level: Level, connection: &Connection) {
        self.revoke(&caller.unit, connection);
        let shared = sharing::begin(connection, &caller.unit, level).await;
        let watch = tasks::spawn(Self::revoke_when_ended(
            Arc::downgrade(self),
            caller.unit.clone(),
            connection.clone(),
        ));
        let grant = Grant {
            level,
            shared,
            _watch: watch,
        };
        locked(&self.grants).insert(caller.unit.clone(), grant);
    }

    async fn revoke_when_ended(access: Weak<Self>, unit: String, connection: Connection) {
        lifetime::ended(unit.clone()).await;
        if let Some(access) = access.upgrade() {
            access.revoke(&unit, &connection);
        }
    }

    pub(crate) fn revoke(&self, unit: &str, connection: &Connection) {
        let Some(grant) = locked(&self.grants).remove(unit) else {
            return;
        };
        if let Some(shared) = grant.shared {
            sharing::end(connection, shared);
        }
    }

    pub(crate) fn revoke_shared(&self, shared: &str, connection: &Connection) {
        let units: HashSet<String> = locked(&self.grants)
            .iter()
            .filter(|(_, grant)| grant.shared.as_deref() == Some(shared))
            .map(|(unit, _)| unit.clone())
            .collect();
        for unit in units {
            self.revoke(&unit, connection);
        }
    }
}
