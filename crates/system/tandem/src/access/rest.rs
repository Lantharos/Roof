use std::sync::Arc;
use std::time::{Duration, Instant};

use async_executor::Task;
use zbus::Connection;

use super::callers::Caller;
use super::grants::{WindowAccess, locked};
use super::sharing;
use crate::errors::Answer;
use crate::tasks;

/// How long a program can go without using Tandem before it lets go of the
/// desktop. It keeps its permission and takes up again with its next call.
pub(super) const IDLE: Duration = Duration::from_secs(5 * 60);
const FINISHED: Duration = Duration::from_secs(3);

pub(super) struct Rest {
    at: Instant,
    _task: Task<()>,
}

impl WindowAccess {
    pub(super) fn rest_after(
        self: &Arc<Self>,
        quiet: Duration,
        caller: &Caller,
        connection: &Connection,
    ) -> Rest {
        let access = Arc::downgrade(self);
        let caller = caller.clone();
        let connection = connection.clone();
        let mut wait = quiet;
        Rest {
            at: Instant::now() + quiet,
            _task: tasks::spawn(async move {
                while !wait.is_zero() {
                    async_io::Timer::after(wait).await;
                    let Some(access) = access.upgrade() else {
                        return;
                    };
                    wait = access.rest(&caller, &connection);
                }
            }),
        }
    }

    /// Lets go of what a program holds once it has been quiet for long
    /// enough, or says how much longer that takes.
    fn rest(&self, caller: &Caller, connection: &Connection) -> Duration {
        let mut grants = locked(&self.grants);
        let Some(grant) = grants.get_mut(caller) else {
            return Duration::ZERO;
        };
        let left = grant.rest.at.saturating_duration_since(Instant::now());
        if !left.is_zero() {
            return left;
        }
        if let Some(shared) = grant.shared.take() {
            sharing::end(connection, shared);
        }
        std::mem::take(&mut grant.input).revoke();
        for id in &grant.windows {
            self.desk.handoff(*id, false);
        }
        self.presence(&grants);
        Duration::ZERO
    }

    /// Lets go of the desktop shortly, unless the program calls again first,
    /// as another agent in the same program may.
    pub(crate) fn finish(self: &Arc<Self>, caller: &Caller, connection: &Connection) {
        if let Some(grant) = locked(&self.grants).get_mut(caller)
            && grant.shared.is_some()
        {
            grant.rest = self.rest_after(FINISHED, caller, connection);
        }
    }

    /// Notes that a program is at work, and takes up again what it let go of.
    pub(crate) async fn touch(
        self: &Arc<Self>,
        caller: &Caller,
        connection: &Connection,
    ) -> Answer<()> {
        if self.at_work(caller) {
            return Ok(());
        }
        let _turn = self.waking.lock().await;
        if self.at_work(caller) {
            return Ok(());
        }
        let Some((level, kept)) = locked(&self.grants)
            .get(caller)
            .map(|grant| (grant.level, grant.kept.clone()))
        else {
            return Ok(());
        };
        let app = caller.app.as_deref().unwrap_or(&caller.unit);
        let shared = sharing::begin(connection, app, level, &kept).await?;
        {
            let mut grants = locked(&self.grants);
            let Some(grant) = grants
                .get_mut(caller)
                .filter(|grant| grant.shared.is_none())
            else {
                sharing::end(connection, shared);
                return Ok(());
            };
            grant.shared = Some(shared);
            grant.rest = self.rest_after(IDLE, caller, connection);
            let windows = grant.windows.clone();
            self.presence(&grants);
            for id in windows {
                self.desk.handoff(id, true);
            }
        }
        self.desk.measure().await;
        Ok(())
    }

    /// Whether a program has nothing to take up again, putting off its rest.
    fn at_work(&self, caller: &Caller) -> bool {
        let mut grants = locked(&self.grants);
        let Some(grant) = grants.get_mut(caller) else {
            return true;
        };
        let working = grant.shared.is_some();
        if working {
            grant.rest.at = Instant::now() + IDLE;
        }
        working
    }
}
