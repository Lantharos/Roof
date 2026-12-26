use std::os::fd::{AsFd, OwnedFd};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use i18n::t;
use luft_identity::caller::{self, pid_of};
use status::policy::Policy as Organization;
use zbus::fdo::DBusProxy;
use zbus::message::Header;
use zbus::names::BusName;
use zbus::object_server::SignalEmitter;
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
    actions: async_lock::Mutex<()>,
    last_input: Mutex<Option<Instant>>,
}

mod session;
use session::mouse_button;

#[cfg_attr(test, luft_dbus_macros::introspect)]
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
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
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
        Self::enabled_changed(&emitter, enabled).await?;
        Ok(())
    }

    #[zbus(signal)]
    async fn enabled_changed(emitter: &SignalEmitter<'_>, enabled: bool) -> zbus::Result<()>;

    async fn request_desktop(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        let (caller, _) = self.caller(&header, connection).await?;
        self.require_open(connection).await?;
        self.desktop()?
            .require(&caller, Level::See, connection)
            .await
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
        let level = if !handle.is_empty() || self.policy.held(&caller) == Some(Level::Private) {
            Level::Private
        } else {
            Level::See
        };
        self.policy.require(&caller, level, connection).await?;
        self.require_open(connection).await?;
        self.windows.measure().await;
        let windows = match handle.as_str() {
            "" => self.windows.listed(),
            handle => self.policy.windows_of(handle, &caller, &self.windows)?,
        };
        let desktop = self.policy.held(&caller) >= Some(Level::See);
        Ok(windows
            .iter()
            .filter(|w| desktop || self.policy.scoped(&caller, w))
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
        self.policy
            .require(&caller, Level::Private, connection)
            .await?;
        self.require_open(connection).await?;
        self.windows.measure().await;
        let windows = self.policy.windows_of(&handle, &caller, &self.windows)?;
        let desktop = self.policy.held(&caller) >= Some(Level::See);
        let windows: Vec<_> = windows
            .into_iter()
            .filter(|w| desktop || self.policy.scoped(&caller, w))
            .collect();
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
        self.require_open(connection).await?;
        access.require(&caller, Level::Private, connection).await?;
        self.require_open(connection).await?;
        access
            .handoff(&caller, &self.windows.by_id(window)?, away, connection)
            .await
    }

    async fn color(
        &self,
        rgb: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        if rgb > 0xffffff && rgb != u32::MAX {
            return Err(TandemError::InvalidArgs(t!(L10N, "tandem-error-drawing")));
        }
        self.private_color(&header, connection, Some(rgb)).await
    }

    async fn caption(
        &self,
        text: String,
        at: Vec<i32>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), TandemError> {
        if !matches!(at.len(), 0 | 2) || text.len() > 240 || text.chars().any(char::is_control) {
            return Err(TandemError::InvalidArgs(t!(L10N, "tandem-error-drawing")));
        }
        self.private_color(&header, connection, None).await?;
        self.windows.caption(text, at.as_slice().try_into().ok());
        Ok(())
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
        self.agent_color(&caller)?;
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
        self.agent_color(&caller)?;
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
        self.windows.activity();
        let nodes = self.windows.inspect(connection, &window).await?;
        self.require_open(connection).await?;
        let current = self.windows.by_id(window.id)?;
        if current.identifier != window.identifier
            || current.pid != window.pid
            || current.title != window.title
            || (self.policy.held(&caller) < Some(Level::See)
                && !(self.policy.held(&caller).is_some() && self.policy.scoped(&caller, &current)))
        {
            return Ok("[]".into());
        }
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
        self.windows.activity();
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
        self.windows.activity();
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
        self.policy
            .require(
                &caller,
                if workspace {
                    Level::Private
                } else {
                    Level::Use
                },
                connection,
            )
            .await?;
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
        self.windows.measure().await;
        let window = self
            .permitted(&caller, window.id, Level::See, connection)
            .await?;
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
