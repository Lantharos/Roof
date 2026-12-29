use super::*;

impl Service {
    pub(super) async fn listed(
        &self,
        handle: &str,
        caller: &Caller,
        connection: &Connection,
    ) -> Answer<Vec<Described>> {
        self.require_open(connection).await?;
        let level = if !handle.is_empty() || self.policy.held(caller) == Some(Level::Private) {
            Level::Private
        } else {
            Level::See
        };
        self.policy.require(caller, level, connection).await?;
        self.require_open(connection).await?;
        self.windows.measure().await;
        let windows = match handle {
            "" => self.windows.listed(),
            handle => self.policy.windows_of(handle, caller, &self.windows)?,
        };
        let desktop = self.policy.held(caller) >= Some(Level::See);
        Ok(windows
            .iter()
            .filter(|w| desktop || self.policy.scoped(caller, w))
            .map(|window| self.describe(window, caller))
            .collect())
    }

    pub(super) async fn opened_by(
        &self,
        handle: &str,
        caller: &Caller,
        connection: &Connection,
    ) -> Answer<Described> {
        self.require_open(connection).await?;
        self.policy
            .require(caller, Level::Private, connection)
            .await?;
        self.require_open(connection).await?;
        self.windows.measure().await;
        let windows = self.policy.windows_of(handle, caller, &self.windows)?;
        let desktop = self.policy.held(caller) >= Some(Level::See);
        let windows: Vec<_> = windows
            .into_iter()
            .filter(|w| desktop || self.policy.scoped(caller, w))
            .collect();
        let window = windows
            .iter()
            .find(|window| window.activated)
            .or_else(|| windows.iter().max_by_key(|window| window.id))
            .ok_or_else(|| {
                TandemError::NotFound(t!(
                    L10N,
                    "tandem-error-no-window-for-handle",
                    handle = handle
                ))
            })?;
        Ok(self.describe(window, caller))
    }

    pub(super) async fn nodes(
        &self,
        window: u64,
        caller: &Caller,
        connection: &Connection,
    ) -> Answer<String> {
        Self::may_capture()?;
        let window = self
            .permitted(caller, window, Level::See, connection)
            .await?;
        self.windows.sees(Some(window.id));
        let nodes = self.windows.inspect(connection, &window).await?;
        self.require_open(connection).await?;
        let current = self.windows.by_id(window.id)?;
        if current.identifier != window.identifier
            || current.pid != window.pid
            || current.title != window.title
            || (self.policy.held(caller) < Some(Level::See)
                && !(self.policy.held(caller).is_some() && self.policy.scoped(caller, &current)))
        {
            return Ok("[]".into());
        }
        Ok(nodes)
    }

    pub(super) async fn start(
        &self,
        caller: &Caller,
        own: &OwnedFd,
        program: &OwnedFd,
        workspace: bool,
        connection: &Connection,
    ) -> Answer<String> {
        self.require_open(connection).await?;
        self.policy
            .require(
                caller,
                if workspace {
                    Level::Private
                } else {
                    Level::Use
                },
                connection,
            )
            .await?;
        self.require_open(connection).await?;
        let handle = self.policy.launch(caller, own, program).await?;
        if workspace {
            let access = self.desktop()?;
            access
                .scope(caller, access.launches.by_handle(&handle, caller)?)
                .await?;
        }
        Ok(handle)
    }
}
