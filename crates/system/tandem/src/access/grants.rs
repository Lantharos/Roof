use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use async_executor::Task;
use async_lock::OnceCell;
use i18n::t;
use zbus::Connection;

use super::callers::Caller;
use super::launches::Launches;
use super::prompt::{self, Reply};
use super::rest::Rest;
use super::{Level, lifetime, sharing};
use crate::L10N;
use crate::errors::{Answer, TandemError};
use crate::tasks;

pub(super) struct Grant {
    color: u32,
    revoked: std::os::fd::OwnedFd,
    _lifetime: std::os::fd::OwnedFd,
    pub(super) windows: std::collections::HashSet<u64>,
    scopes: Vec<String>,
    pub(super) input: Arc<crate::control::Input>,
    pub(super) level: Level,
    pub(super) kept: String,
    /// What the privacy menu lists it as, unless the program is resting.
    pub(super) shared: Option<String>,
    pub(super) rest: Rest,
    _watch: Task<()>,
}

type Key = (Caller, Level);

/// What the person allowed each program to do with their windows, until
/// it quits, and what they declined.
pub(crate) struct WindowAccess {
    pub(super) desk: Arc<crate::control::Desk>,
    pub(crate) switch: super::switch::Switch,
    pub(crate) launches: Arc<Launches>,
    pub(super) grants: Mutex<HashMap<Caller, Grant>>,
    pub(super) waking: async_lock::Mutex<()>,
    asking: Mutex<HashMap<Key, Arc<OnceCell<bool>>>>,
    declined: Mutex<HashMap<Key, Task<()>>>,
    prompting: async_lock::Mutex<()>,
}

pub(super) fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().expect("never poisoned")
}

impl WindowAccess {
    pub(crate) fn shared_window(&self, caller: &Caller, id: u64) -> bool {
        locked(&self.grants)
            .get(caller)
            .is_some_and(|g| g.windows.contains(&id))
    }

    pub(crate) async fn handoff(
        &self,
        caller: &Caller,
        window: &crate::control::Window,
        away: bool,
        connection: &Connection,
    ) -> Answer<()> {
        let id = window.id;
        let _turn = self.prompting.lock().await;
        let generation = self.switch.generation()?;
        if away && self.held(caller) != Some(Level::Use) {
            let label = format!("{} — {}", window.app_id, window.title)
                .chars()
                .filter(|c| {
                    !c.is_control() && !matches!(*c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
                })
                .take(80)
                .collect::<String>();
            let reply = prompt::ask(
                connection,
                Level::Private,
                caller.app.as_deref().unwrap_or_default(),
                &caller.revision,
                &label,
            )
            .await?;
            if reply != Reply::UntilQuit || self.switch.generation()? != generation {
                return Err(TandemError::Denied(t!(L10N, "tandem-error-not-allowed")));
            }
        }
        let busy = || TandemError::Busy(t!(L10N, "tandem-error-handoff"));
        {
            let mut grants = locked(&self.grants);
            if away && (window.away || grants.values().any(|g| g.windows.contains(&id))) {
                return Err(busy());
            }
            let grant = grants.get_mut(caller).ok_or_else(busy)?;
            if away {
                grant.windows.insert(id);
            } else if !grant.windows.remove(&id) && grant.level != Level::Use {
                return Err(busy());
            }
            self.desk.handoff(id, away);
        }
        self.desk.measure().await;
        if self
            .desk
            .model()
            .windows
            .iter()
            .any(|w| w.id == id && w.away == away)
        {
            return Ok(());
        }
        if let Some(grant) = locked(&self.grants).get_mut(caller) {
            grant.windows.remove(&id);
        }
        Err(busy())
    }
    pub(crate) async fn scope(
        self: &Arc<Self>,
        caller: &Caller,
        launch: Arc<super::Launch>,
    ) -> Answer<()> {
        {
            let mut grants = locked(&self.grants);
            let grant = grants
                .get_mut(caller)
                .ok_or_else(|| TandemError::Denied(t!(L10N, "tandem-error-not-allowed")))?;
            grant.scopes.push(launch.unit.clone());
            self.desk.scope(launch.unit.clone(), true);
        }
        let access = Arc::downgrade(self);
        let caller = caller.clone();
        tasks::spawn(async move {
            launch.gone().await;
            let Some(access) = access.upgrade() else {
                return;
            };
            access.desk.scope(launch.unit.clone(), false);
            let mut grants = locked(&access.grants);
            if let Some(grant) = grants.get_mut(&caller) {
                grant.scopes.retain(|unit| *unit != launch.unit);
                access.presence(&grants);
            }
        })
        .detach();
        self.desk.measure().await;
        Ok(())
    }
    pub(crate) fn watch(&self, caller: &Caller) -> Answer<zbus::OwnedFd> {
        let grants = locked(&self.grants);
        let grant = grants
            .get(caller)
            .ok_or_else(|| TandemError::Denied(t!(L10N, "tandem-error-not-allowed")))?;
        Ok(grant.revoked.try_clone()?.into())
    }

    pub(crate) fn apply_color(&self, caller: &Caller, choice: Option<u32>) -> Answer<()> {
        let mut grants = locked(&self.grants);
        let grant = grants
            .get_mut(caller)
            .ok_or_else(|| TandemError::Denied(t!(L10N, "tandem-error-not-allowed")))?;
        if let Some(rgb) = choice {
            grant.color = rgb;
        }
        self.desk.color(grant.color);
        Ok(())
    }

    pub(crate) fn input(&self, caller: &Caller) -> Answer<Arc<crate::control::Input>> {
        locked(&self.grants)
            .get(caller)
            .map(|g| g.input.clone())
            .ok_or_else(|| TandemError::Denied(t!(L10N, "tandem-error-not-allowed")))
    }
    pub(crate) fn new(desk: Arc<crate::control::Desk>) -> std::io::Result<Arc<Self>> {
        Ok(Arc::new(Self {
            desk,
            switch: super::switch::Switch::load()?,
            launches: Arc::default(),
            grants: Mutex::default(),
            asking: Mutex::default(),
            declined: Mutex::default(),
            prompting: async_lock::Mutex::new(()),
            waking: async_lock::Mutex::new(()),
        }))
    }

    pub(crate) fn held(&self, caller: &Caller) -> Option<Level> {
        if !self.switch.enabled() {
            return None;
        }
        locked(&self.grants).get(caller).map(|grant| grant.level)
    }

    pub(crate) async fn require(
        self: &Arc<Self>,
        caller: &Caller,
        level: Level,
        connection: &Connection,
    ) -> Answer<()> {
        self.switch.generation()?;
        if self.held(caller).is_some_and(|held| held >= level) {
            return Ok(());
        }
        let declined = locked(&self.declined)
            .keys()
            .any(|(unit, declined)| unit == caller && *declined <= level);
        if declined {
            return Err(TandemError::Denied(t!(
                L10N,
                "tandem-error-declined-until-quit"
            )));
        }
        let key = (caller.clone(), level);
        let asking = locked(&self.asking).entry(key.clone()).or_default().clone();
        let allowed = asking
            .get_or_try_init(|| self.ask(caller, level, connection))
            .await
            .copied();
        locked(&self.asking).remove(&key);
        match allowed? {
            true => Ok(()),
            false => Err(TandemError::Denied(t!(L10N, "tandem-error-not-allowed"))),
        }
    }

    async fn ask(
        self: &Arc<Self>,
        caller: &Caller,
        level: Level,
        connection: &Connection,
    ) -> Answer<bool> {
        let generation = self.switch.generation()?;
        let _turn = self.prompting.lock().await;
        if generation != self.switch.generation()?
            || locked(&self.declined)
                .keys()
                .any(|(who, denied)| who == caller && *denied <= level)
        {
            return Ok(false);
        }
        if self.held(caller).is_some_and(|held| held >= level) {
            return Ok(true);
        }
        let reply = prompt::ask(
            connection,
            level,
            caller.app.as_deref().unwrap_or_default(),
            &caller.revision,
            "",
        )
        .await?;
        match reply {
            Reply::UntilQuit => self.grant(caller, level, connection, "").await?,
            Reply::Deny => {
                self.decline(caller, level);
                return Ok(false);
            }
            Reply::Always(id) => self.grant(caller, level, connection, &id).await?,
        }
        if self.switch.generation().ok() != Some(generation) {
            self.revoke(caller, connection);
            return Err(TandemError::Denied(t!(L10N, "tandem-disabled")));
        }
        Ok(true)
    }

    pub(crate) fn revoke_all(&self, connection: &Connection) {
        let grants = {
            let mut current = locked(&self.grants);
            self.desk.observe(0);
            std::mem::take(&mut *current)
        };
        for grant in grants.into_values() {
            grant.input.revoke();
            if let Some(shared) = grant.shared {
                sharing::end(connection, shared);
            }
        }
    }

    fn decline(self: &Arc<Self>, caller: &Caller, level: Level) {
        let key = (caller.clone(), level);
        let access = Arc::downgrade(self);
        let forgotten = key.clone();
        let watch = tasks::spawn(async move {
            lifetime::ended(forgotten.0.unit.clone()).await;
            if let Some(access) = access.upgrade() {
                locked(&access.declined).remove(&forgotten);
            }
        });
        locked(&self.declined).insert(key, watch);
    }

    async fn grant(
        self: &Arc<Self>,
        caller: &Caller,
        level: Level,
        connection: &Connection,
        id: &str,
    ) -> Answer<()> {
        let (revoked, lifetime) = rustix::pipe::pipe_with(
            rustix::pipe::PipeFlags::CLOEXEC | rustix::pipe::PipeFlags::NONBLOCK,
        )
        .map_err(std::io::Error::from)?;
        let shared = sharing::begin(
            connection,
            caller.app.as_deref().unwrap_or(&caller.unit),
            level,
            id,
        )
        .await?;
        let watch = tasks::spawn(Self::revoke_when_ended(
            Arc::downgrade(self),
            caller.clone(),
            connection.clone(),
        ));
        let grant = Grant {
            color: u32::MAX,
            revoked,
            _lifetime: lifetime,
            windows: Default::default(),
            scopes: Vec::new(),
            input: Arc::default(),
            level,
            kept: id.to_owned(),
            shared: Some(shared),
            rest: self.rest_after(super::rest::IDLE, caller, connection),
            _watch: watch,
        };
        let mut grants = locked(&self.grants);
        let mut grant = grant;
        if let Some(old) = grants.remove(caller) {
            grant.color = old.color;
            grant.windows = old.windows;
            grant.scopes = old.scopes;
            grant.input = old.input;
            grant.revoked = old.revoked;
            grant._lifetime = old._lifetime;
            if let Some(shared) = old.shared {
                sharing::end(connection, shared);
            }
        }
        grants.insert(caller.clone(), grant);
        self.presence(&grants);
        Ok(())
    }

    async fn revoke_when_ended(access: Weak<Self>, caller: Caller, connection: Connection) {
        lifetime::ended(caller.unit.clone()).await;
        if let Some(access) = access.upgrade() {
            access.revoke(&caller, &connection);
        }
    }

    pub(super) fn presence(&self, grants: &HashMap<Caller, Grant>) {
        let awake = |grant: &Grant| grant.shared.is_some();
        self.desk.observe(
            if grants.values().any(|g| awake(g) && g.level >= Level::See) {
                2
            } else if grants.values().any(|g| awake(g) || !g.scopes.is_empty()) {
                1
            } else {
                0
            },
        );
    }

    pub(crate) fn revoke(&self, caller: &Caller, connection: &Connection) {
        let mut grants = locked(&self.grants);
        let Some(grant) = grants.remove(caller) else {
            return;
        };
        for id in grant.windows {
            self.desk.handoff(id, false);
        }
        for unit in grant.scopes {
            self.desk.scope(unit, false);
        }
        self.presence(&grants);
        grant.input.revoke();
        if let Some(shared) = grant.shared {
            sharing::end(connection, shared);
        }
    }

    pub(crate) fn revoke_shared(self: &Arc<Self>, shared: &str, connection: &Connection) {
        let caller = locked(&self.grants)
            .iter()
            .find(|(_, grant)| grant.shared.as_deref() == Some(shared))
            .map(|(caller, _)| caller.clone());
        if let Some(caller) = caller {
            self.decline(&caller, Level::Private);
            self.revoke(&caller, connection);
        }
    }
}
