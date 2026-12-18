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
use crate::access::{Caller, Level, developer_tools_on};
use crate::control::{
    Action, Described, Subject, Window, Windows, capture, parse_combo, send, text_keys,
};
use crate::errors::{Answer, PeekError};
use crate::policy::Policy;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Peek";
const REDRAWING: Duration = Duration::from_secs(2);

pub(crate) struct Service {
    policy: Policy,
    windows: Windows,
    last_input: Mutex<Option<Instant>>,
}

fn mouse_button(button: u32) -> Answer<u32> {
    match button {
        1..=3 => Ok(button),
        _ => Err(PeekError::InvalidArgs(t!(L10N, "peek-error-mouse-button"))),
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

    async fn caller(
        &self,
        header: &Header<'_>,
        connection: &Connection,
    ) -> Answer<(Caller, OwnedFd)> {
        let sender = header
            .sender()
            .ok_or_else(|| PeekError::Failed(t!(L10N, "peek-error-no-caller")))?;
        let credentials = DBusProxy::new(connection)
            .await?
            .get_connection_credentials(BusName::Unique(sender.to_owned()))
            .await?;
        let process = credentials
            .process_fd()
            .ok_or_else(|| PeekError::Failed(t!(L10N, "peek-error-no-caller")))?
            .as_fd()
            .try_clone_to_owned()?;
        if caller::sandboxed(process.as_fd()) != caller::Caller::You {
            return Err(PeekError::Denied(t!(L10N, "peek-error-sandboxed")));
        }
        if !developer_tools_on().await {
            return Err(PeekError::Denied(t!(
                L10N,
                "peek-error-developer-tools-off"
            )));
        }
        let pid = pid_of(process.as_fd());
        let caller = pid.and_then(|pid| self.policy.identify(pid));
        let Some(caller) = caller.filter(|_| pid_of(process.as_fd()) == pid) else {
            return Err(PeekError::Denied(t!(L10N, "peek-error-unknown-caller")));
        };
        self.policy.admit(&caller)?;
        Ok((caller, process))
    }

    async fn require_open(&self, connection: &Connection) -> Answer<()> {
        self.policy.screen().require_open(connection).await
    }

    fn describe(&self, window: &Window, caller: &Caller) -> Described {
        let level = self.policy.held(caller, Some(window));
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
        let window = self.windows.by_id(id)?;
        self.policy
            .require(caller, Some(&window), level, connection)
            .await?;
        self.require_open(connection).await?;
        self.windows.by_id(id)
    }

    fn may_capture() -> Answer<()> {
        match Organization::read().screenshots() {
            true => Ok(()),
            false => Err(PeekError::Denied(t!(L10N, "screenshot-managed"))),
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
        self.windows.bring_forward(id).await?;
        let picture = self.windows.picture(id).await?;
        for (x, y) in action.points() {
            let inside = x >= 0.0
                && y >= 0.0
                && x < f64::from(picture.width)
                && y < f64::from(picture.height);
            if !inside {
                return Err(PeekError::InvalidArgs(t!(
                    L10N,
                    "peek-error-outside",
                    x = x.to_string(),
                    y = y.to_string(),
                    width = picture.width.to_string(),
                    height = picture.height.to_string()
                )));
            }
        }
        self.require_open(connection).await?;
        let missing = PeekError::NotFound(t!(L10N, "peek-error-no-window-id", id = id.to_string()));
        let sent = send(window.identifier, missing, action).await;
        *self.last_input.lock().expect("never poisoned") = Some(Instant::now());
        sent
    }
}

#[interface(name = "com.lantharos.Roof.Peek")]
impl Service {
    async fn list(
        &self,
        handle: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Vec<Described>, PeekError> {
        let (caller, _) = self.caller(&header, connection).await?;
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
    ) -> Result<Described, PeekError> {
        let (caller, _) = self.caller(&header, connection).await?;
        self.require_open(connection).await?;
        self.windows.measure().await;
        let windows = self.policy.windows_of(&handle, &caller, &self.windows)?;
        let window = windows
            .iter()
            .find(|window| window.activated)
            .or_else(|| windows.iter().max_by_key(|window| window.id))
            .ok_or_else(|| {
                PeekError::NotFound(t!(
                    L10N,
                    "peek-error-no-window-for-handle",
                    handle = handle.as_str()
                ))
            })?;
        Ok(self.describe(window, &caller))
    }

    async fn capture_window(
        &self,
        window: u64,
        output: PassedFd,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), PeekError> {
        let (caller, _) = self.caller(&header, connection).await?;
        Self::may_capture()?;
        let window = self
            .permitted(&caller, window, Level::See, connection)
            .await?;
        let subject = Subject::Window {
            identifier: &window.identifier,
            settled: self.redrawing(),
        };
        let late = PeekError::TimedOut(t!(L10N, "peek-error-window-picture-late"));
        capture(subject, output.into(), late).await
    }

    async fn capture_screen(
        &self,
        output: PassedFd,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), PeekError> {
        let (caller, _) = self.caller(&header, connection).await?;
        Self::may_capture()?;
        self.require_open(connection).await?;
        self.policy
            .require(&caller, None, Level::See, connection)
            .await?;
        self.require_open(connection).await?;
        let late = PeekError::TimedOut(t!(L10N, "peek-error-screen-picture-late"));
        capture(Subject::Screen, output.into(), late).await
    }

    async fn launch(
        &self,
        process: PassedFd,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<String, PeekError> {
        let program: OwnedFd = process.into();
        let (caller, own) = self.caller(&header, connection).await?;
        self.policy.launch(&caller, &own, &program).await
    }

    async fn wait_for_window(
        &self,
        handle: String,
        timeout: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<Described, PeekError> {
        let (caller, _) = self.caller(&header, connection).await?;
        let timeout = Duration::from_millis(u64::from(timeout));
        let window = self
            .policy
            .wait_for_window(&handle, &caller, timeout, &self.windows)
            .await?;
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
    ) -> Result<(), PeekError> {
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
    ) -> Result<(), PeekError> {
        if !(1..=3).contains(&count) {
            return Err(PeekError::InvalidArgs(t!(L10N, "peek-error-click-count")));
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
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), PeekError> {
        let action = Action::Drag {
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
    ) -> Result<(), PeekError> {
        if !(-100..=100).contains(&dx) || !(-100..=100).contains(&dy) {
            return Err(PeekError::InvalidArgs("scroll steps out of range".into()));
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
    ) -> Result<(), PeekError> {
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
    ) -> Result<(), PeekError> {
        if hold > 10_000 {
            return Err(PeekError::InvalidArgs("hold duration out of range".into()));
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
    ) -> Result<(), PeekError> {
        let (caller, _) = self.caller(&header, connection).await?;
        self.policy.stop(&handle, &caller).await
    }
}
