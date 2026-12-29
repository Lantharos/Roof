use super::*;

pub(super) fn mouse_button(button: u32) -> Answer<u32> {
    match button {
        1..=3 => Ok(button),
        _ => Err(TandemError::InvalidArgs(t!(
            L10N,
            "tandem-error-mouse-button"
        ))),
    }
}

impl Service {
    pub(crate) fn new(policy: Policy, windows: Windows) -> Self {
        Self {
            policy,
            windows,
            actions: Default::default(),
            last_input: Mutex::default(),
        }
    }

    pub(super) async fn private_color(
        &self,
        header: &Header<'_>,
        connection: &Connection,
        color: Option<u32>,
    ) -> Answer<()> {
        let (caller, _) = self.identify(header, connection).await?;
        self.require_open(connection).await?;
        let access = self.desktop()?;
        access.touch(&caller, connection).await?;
        access.require(&caller, Level::Private, connection).await?;
        self.require_open(connection).await?;
        access.apply_color(&caller, color)
    }

    pub(super) fn agent_color(&self, caller: &Caller) -> Answer<()> {
        if let Policy::Desktop { access } = &self.policy {
            access.apply_color(caller, None)?;
        }
        Ok(())
    }

    pub(super) async fn identify(
        &self,
        header: &Header<'_>,
        connection: &Connection,
    ) -> Answer<(Caller, OwnedFd)> {
        let sender = header
            .sender()
            .ok_or_else(|| TandemError::Failed(t!(L10N, "tandem-error-no-caller")))?;
        let credentials = DBusProxy::new(connection)
            .await?
            .get_connection_credentials(BusName::Unique(sender.to_owned()))
            .await?;
        let process = credentials
            .process_fd()
            .ok_or_else(|| TandemError::Failed(t!(L10N, "tandem-error-no-caller")))?
            .as_fd()
            .try_clone_to_owned()?;
        if caller::sandboxed(process.as_fd()) != caller::Caller::You {
            return Err(TandemError::Denied(t!(L10N, "tandem-error-sandboxed")));
        }
        let pid = pid_of(process.as_fd());
        let caller = pid.and_then(crate::access::identify);
        let Some(caller) = caller.filter(|_| pid_of(process.as_fd()) == pid) else {
            return Err(TandemError::Denied(t!(L10N, "tandem-error-unknown-caller")));
        };
        self.policy.admit(&caller)?;
        Ok((caller, process))
    }

    pub(super) fn desktop(&self) -> Answer<&std::sync::Arc<WindowAccess>> {
        match &self.policy {
            Policy::Desktop { access } => Ok(access),
            Policy::Hidden { .. } => Err(TandemError::Denied(t!(L10N, "tandem-error-not-allowed"))),
        }
    }

    pub(super) async fn caller(
        &self,
        header: &Header<'_>,
        connection: &Connection,
    ) -> Answer<(Caller, OwnedFd)> {
        let (caller, process) = self.identify(header, connection).await?;
        match &self.policy {
            Policy::Desktop { access } => {
                access.switch.generation()?;
                access.touch(&caller, connection).await?;
            }
            Policy::Hidden { input, .. } => input.watch(crate::host::check(&process).await?)?,
        }
        Ok((caller, process))
    }

    pub(super) async fn require_open(&self, connection: &Connection) -> Answer<()> {
        self.policy.screen().require_open(connection).await
    }

    pub(super) fn describe(&self, window: &Window, caller: &Caller) -> Described {
        let level = if self.policy.scoped(caller, window) {
            Some(Level::Use)
        } else {
            self.policy.held(caller)
        };
        self.windows
            .describe(window, level, &self.policy.handle_of(caller, window))
    }

    pub(super) async fn permitted(
        &self,
        caller: &Caller,
        id: u64,
        level: Level,
        connection: &Connection,
    ) -> Answer<Window> {
        self.require_open(connection).await?;
        let scoped = self.policy.scoped(caller, &self.windows.by_id(id)?);
        let required = if scoped { Level::Private } else { level };
        self.policy.require(caller, required, connection).await?;
        self.require_open(connection).await?;
        let window = self.windows.by_id(id)?;
        if self.policy.held(caller) < Some(required)
            || (scoped && !self.policy.scoped(caller, &window))
        {
            return Err(TandemError::Denied(t!(L10N, "tandem-error-not-allowed")));
        }
        Ok(window)
    }

    pub(super) fn may_capture() -> Answer<()> {
        match Organization::read().screenshots() {
            true => Ok(()),
            false => Err(TandemError::Denied(t!(L10N, "screenshot-managed"))),
        }
    }

    pub(super) fn redrawing(&self) -> bool {
        self.last_input
            .lock()
            .expect("never poisoned")
            .is_some_and(|sent| sent.elapsed() < REDRAWING)
    }

    pub(super) async fn control(
        &self,
        id: u64,
        action: Action,
        header: Header<'_>,
        connection: &Connection,
    ) -> Answer<()> {
        let (caller, _) = self.caller(&header, connection).await?;
        let window = self.permitted(&caller, id, Level::Use, connection).await?;
        if window.paused {
            return Err(TandemError::Busy(t!(L10N, "tandem-error-paused")));
        }

        let _action = self.actions.lock().await;
        let picture = self.windows.picture(id).await?;
        for (x, y) in action.points() {
            let inside = x >= 0.0
                && y >= 0.0
                && x < f64::from(picture.width)
                && y < f64::from(picture.height);
            if !inside {
                return Err(TandemError::InvalidArgs(t!(
                    L10N,
                    "tandem-error-outside",
                    x = x.to_string(),
                    y = y.to_string(),
                    width = picture.width.to_string(),
                    height = picture.height.to_string()
                )));
            }
        }
        self.require_open(connection).await?;
        let missing =
            TandemError::NotFound(t!(L10N, "tandem-error-no-window-id", id = id.to_string()));
        let input = match &self.policy {
            Policy::Hidden { input, .. } => input.input()?,
            Policy::Desktop { access } => access.input(&caller)?,
        };
        let current = self.windows.by_id(id)?;
        if current.identifier != window.identifier
            || (!self.policy.scoped(&caller, &current)
                && self.policy.held(&caller) != Some(Level::Use))
        {
            return Err(TandemError::Denied(t!(L10N, "tandem-error-not-allowed")));
        }
        self.agent_color(&caller)?;
        let sent = input.send(window.identifier, missing, action).await;
        if sent.is_err() && input.revoked() {
            return Err(TandemError::Denied(t!(L10N, "tandem-error-not-allowed")));
        }
        if sent.is_err() && self.windows.by_id(id)?.paused {
            return Err(TandemError::Busy(t!(L10N, "tandem-error-paused")));
        }
        *self.last_input.lock().expect("never poisoned") = Some(Instant::now());
        sent
    }
}
