use std::os::fd::{AsFd, OwnedFd};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use i18n::t;
use luft_identity::caller::{self, pid_of};
use status::policy::Policy as Organization;
use zbus::fdo::DBusProxy;
use zbus::message::Header;
use zbus::names::BusName;
use zbus::{Connection, OwnedFd as PassedFd, interface};

use crate::L10N;
use crate::access::{Caller, Level, WindowAccess};
use crate::control::{
    Action, Described, Subject, Window, Windows, capture, parse_combo, text_keys,
};
use crate::errors::{Answer, TandemError};
use crate::policy::Policy;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Tandem";
const REDRAWING: Duration = Duration::from_secs(2);

pub(crate) struct Service {
    policy: Policy,
    windows: Windows,
    last_input: Mutex<Option<Instant>>,
}

fn mouse_button(button: u32) -> Answer<u32> {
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
            last_input: Mutex::default(),
        }
    }

    async fn identify(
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

    fn desktop(&self) -> Answer<&std::sync::Arc<WindowAccess>> {
        match &self.policy {
            Policy::Desktop { access } => Ok(access),
            Policy::Hidden { .. } => Err(TandemError::Denied(t!(L10N, "tandem-error-not-allowed"))),
        }
    }

    async fn caller(
        &self,
        header: &Header<'_>,
        connection: &Connection,
    ) -> Answer<(Caller, OwnedFd)> {
        let (caller, process) = self.identify(header, connection).await?;
        match &self.policy {
            Policy::Desktop { access } => {
                access.switch.generation()?;
            }
            Policy::Hidden { input, .. } => input.watch(crate::host::check(&process).await?)?,
        }
        Ok((caller, process))
    }

    async fn require_open(&self, connection: &Connection) -> Answer<()> {
        self.policy.screen().require_open(connection).await
    }

    fn describe(&self, window: &Window, caller: &Caller) -> Described {
        let level = self.policy.held(caller);
        self.windows
            .describe(window, level, &self.policy.handle_of(caller, window))
    }

    async fn permitted(
        &self,
        caller: &Caller,
        id: u64,
        level: Level,
        connection: &Connection,
    ) -> Answer<Window> {
        self.require_open(connection).await?;
        self.windows.by_id(id)?;
        self.policy.require(caller, level, connection).await?;
        self.require_open(connection).await?;
        self.windows.by_id(id)
    }

    fn may_capture() -> Answer<()> {
        match Organization::read().screenshots() {
            true => Ok(()),
            false => Err(TandemError::Denied(t!(L10N, "screenshot-managed"))),
        }
    }

    fn redrawing(&self) -> bool {
        self.last_input
            .lock()
            .expect("never poisoned")
            .is_some_and(|sent| sent.elapsed() < REDRAWING)
    }

    async fn control(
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

#[interface(name = "com.lantharos.Roof.Tandem")]
impl Service {
    async fn enabled(&self) -> Result<bool, TandemError> {
        Ok(self.desktop()?.switch.enabled())
    }

    async fn set_enabled(
        &self,
        enabled: bool,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        const SETTINGS: &str = "/usr/lib/sabine/com.lantharos.settings/settings";
        const KESTREL: &str = "/usr/bin/kestrel";
        let allowed: &[&str] = if enabled {
            &[SETTINGS]
        } else {
            &[SETTINGS, KESTREL]
        };
        if caller::luft_program(connection, &header, allowed)
            .await
            .is_none()
        {
            return Err(TandemError::Denied(t!(L10N, "tandem-settings-only")));
        }
        self.desktop()?.configure(enabled, connection)?;
        connection
            .emit_signal(
                None::<&str>,
                PATH,
                crate::NAME,
                "EnabledChanged",
                &(enabled,),
            )
            .await?;
        Ok(())
    }

    async fn request_private(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.identify(&header, connection).await?;
        self.require_open(connection).await?;
        self.desktop()?
            .require(&caller, Level::Private, connection)
            .await?;
        self.require_open(connection).await
    }

    async fn check_private(
        &self,
        process: PassedFd,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<PassedFd, TandemError> {
        let access = self.desktop()?;
        access.switch.generation()?;
        let pid = pid_of(process.as_fd());
        let Some(owner) = pid
            .and_then(crate::access::identify)
            .filter(|_| pid == pid_of(process.as_fd()))
        else {
            return Err(TandemError::Denied(t!(L10N, "tandem-error-not-allowed")));
        };
        self.require_open(connection).await?;
        access.watch(&owner)
    }

    async fn list(
        &self,
        handle: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Vec<Described>, TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        self.require_open(connection).await?;
        self.policy.require(&caller, Level::See, connection).await?;
        self.require_open(connection).await?;
        self.windows.measure().await;
        let windows = match handle.as_str() {
            "" => self.windows.listed(),
            handle => self.policy.windows_of(handle, &caller, &self.windows)?,
        };
        Ok(windows
            .iter()
            .map(|window| self.describe(window, &caller))
            .collect())
    }

    async fn handle_window(
        &self,
        handle: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Described, TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        self.require_open(connection).await?;
        self.policy.require(&caller, Level::See, connection).await?;
        self.require_open(connection).await?;
        self.windows.measure().await;
        let windows = self.policy.windows_of(&handle, &caller, &self.windows)?;
        let window = windows
            .iter()
            .find(|window| window.activated)
            .or_else(|| windows.iter().max_by_key(|window| window.id))
            .ok_or_else(|| {
                TandemError::NotFound(t!(
                    L10N,
                    "tandem-error-no-window-for-handle",
                    handle = handle.as_str()
                ))
            })?;
        Ok(self.describe(window, &caller))
    }

    async fn focus(
        &self,
        window: u64,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        if self
            .permitted(&caller, window, Level::Use, connection)
            .await?
            .paused
        {
            return Err(TandemError::Busy(t!(L10N, "tandem-error-paused")));
        }
        self.windows.bring_forward(window).await
    }

    async fn handoff(
        &self,
        window: u64,
        away: bool,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        let access = self.desktop()?;
        self.permitted(&caller, window, Level::Use, connection)
            .await?;
        access.handoff(&caller, window, away).await
    }

    async fn draw(
        &self,
        window: u64,
        kind: String,
        points: Vec<i32>,
        text: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        if self
            .permitted(&caller, window, Level::Use, connection)
            .await?
            .paused
        {
            return Err(TandemError::Busy(t!(L10N, "tandem-error-paused")));
        }
        self.windows.draw(window, kind, points, text).await
    }

    async fn sketch(
        &self,
        window: u64,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Vec<i32>, TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        let target = self
            .permitted(&caller, window, Level::See, connection)
            .await?;
        if target.sketch.is_empty() {
            return Ok(Vec::new());
        }
        let scale = self.windows.picture(window).await?.scale;
        Ok(target
            .sketch
            .into_iter()
            .map(|p| (f64::from(p) * scale).round() as i32)
            .collect())
    }

    async fn mark(
        &self,
        window: u64,
        area: (i32, i32, i32, i32),
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        self.permitted(&caller, window, Level::Use, connection)
            .await?;
        let scale = self.windows.picture(window).await?.scale;
        let (x, y, w, h) = area;
        self.windows.mark(
            window,
            [x, y, w, h].map(|p| (f64::from(p) / scale).round() as i32),
        );
        Ok(())
    }

    async fn pointed(
        &self,
        window: u64,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Vec<i32>, TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        let target = self
            .permitted(&caller, window, Level::See, connection)
            .await?;
        let Some(area) = target.pointed else {
            return Ok(Vec::new());
        };
        let scale = self.windows.picture(window).await?.scale;
        Ok(area.map(|p| (f64::from(p) * scale).round() as i32).to_vec())
    }

    async fn inspect(
        &self,
        window: u64,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<String, TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        Self::may_capture()?;
        let window = self
            .permitted(&caller, window, Level::See, connection)
            .await?;
        if !window.semantics {
            return Ok("[]".into());
        }
        let nodes = self.windows.inspect(window.id).await?;
        self.require_open(connection).await?;
        Ok(nodes)
    }

    async fn capture_window(
        &self,
        window: u64,
        output: PassedFd,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        Self::may_capture()?;
        let window = self
            .permitted(&caller, window, Level::See, connection)
            .await?;
        let subject = Subject::Window {
            identifier: &window.identifier,
            settled: self.redrawing(),
        };
        let late = TandemError::TimedOut(t!(L10N, "tandem-error-window-picture-late"));
        capture(subject, output.into(), late).await
    }

    async fn capture_screen(
        &self,
        output: PassedFd,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        Self::may_capture()?;
        self.require_open(connection).await?;
        self.policy.require(&caller, Level::See, connection).await?;
        self.require_open(connection).await?;
        let late = TandemError::TimedOut(t!(L10N, "tandem-error-screen-picture-late"));
        capture(Subject::Screen, output.into(), late).await
    }

    async fn launch(
        &self,
        process: PassedFd,
        workspace: bool,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<String, TandemError> {
        let program: OwnedFd = process.into();
        let (caller, own) = self.caller(&header, connection).await?;
        self.require_open(connection).await?;
        self.policy.require(&caller, Level::Use, connection).await?;
        self.require_open(connection).await?;
        let handle = self.policy.launch(&caller, &own, &program).await?;
        if workspace {
            let access = self.desktop()?;
            access
                .scope(&caller, access.launches.by_handle(&handle, &caller)?)
                .await?;
        }
        Ok(handle)
    }

    async fn wait_for_window(
        &self,
        handle: String,
        timeout: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Described, TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        let timeout = Duration::from_millis(u64::from(timeout));
        let window = self
            .policy
            .wait_for_window(&handle, &caller, timeout, &self.windows)
            .await?;
        self.policy.require(&caller, Level::See, connection).await?;
        self.require_open(connection).await?;
        self.windows.measure().await;
        let window = self.windows.by_id(window.id)?;
        Ok(self.describe(&window, &caller))
    }

    #[zbus(name = "Move")]
    async fn move_to(
        &self,
        window: u64,
        x: f64,
        y: f64,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        self.control(window, Action::Move((x, y)), header, connection)
            .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn click(
        &self,
        window: u64,
        x: f64,
        y: f64,
        button: u32,
        count: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        if !(1..=3).contains(&count) {
            return Err(TandemError::InvalidArgs(t!(
                L10N,
                "tandem-error-click-count"
            )));
        }
        let action = Action::Click {
            at: (x, y),
            button: mouse_button(button)?,
            count,
        };
        self.control(window, action, header, connection).await
    }

    #[allow(clippy::too_many_arguments)]
    async fn drag(
        &self,
        window: u64,
        x: f64,
        y: f64,
        to_x: f64,
        to_y: f64,
        button: u32,
        modifiers: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let modifiers = if modifiers.is_empty() {
            Vec::new()
        } else {
            let combo = parse_combo(&modifiers)?;
            if !combo.keys.is_empty() {
                return Err(TandemError::InvalidArgs(t!(
                    L10N,
                    "tandem-error-unknown-modifier",
                    modifier = modifiers.as_str()
                )));
            }
            combo.modifiers
        };
        let action = Action::Drag {
            modifiers,
            from: (x, y),
            to: (to_x, to_y),
            button: mouse_button(button)?,
        };
        self.control(window, action, header, connection).await
    }

    #[allow(clippy::too_many_arguments)]
    async fn scroll(
        &self,
        window: u64,
        x: f64,
        y: f64,
        dx: i32,
        dy: i32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        if !(-100..=100).contains(&dx) || !(-100..=100).contains(&dy) {
            return Err(TandemError::InvalidArgs("scroll steps out of range".into()));
        }
        let action = Action::Scroll { at: (x, y), dx, dy };
        self.control(window, action, header, connection).await
    }

    #[zbus(name = "Type")]
    async fn type_text(
        &self,
        window: u64,
        text: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        self.control(window, Action::Type(text_keys(&text)), header, connection)
            .await
    }

    async fn key(
        &self,
        window: u64,
        combo: String,
        hold: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        if hold > 10_000 {
            return Err(TandemError::InvalidArgs(
                "hold duration out of range".into(),
            ));
        }
        let action = Action::Press {
            combo: parse_combo(&combo)?,
            hold: Duration::from_millis(u64::from(hold)),
        };
        self.control(window, action, header, connection).await
    }

    async fn stop(
        &self,
        handle: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.identify(&header, connection).await?;
        self.policy.stop(&handle, &caller).await
    }
}
