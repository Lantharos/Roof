use std::fs::OpenOptions;
use std::io::Write;
use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::future;
use i18n::t;
use zbus::Connection;

use crate::L10N;
use crate::access::{Caller, Launch, Level, Screen, WindowAccess, cgroup_of};
use crate::control::{Window, Windows};
use crate::errors::{Answer, TandemError};

/// Who may use tandem and on what: the program that owns a hidden display,
/// or, on the person's desktop, whoever they allow.
pub(crate) enum Policy {
    Hidden {
        owner: Caller,
        handle: String,
        input: Arc<crate::host::PrivateInput>,
    },
    Desktop {
        access: Arc<WindowAccess>,
    },
}

impl Policy {
    pub(crate) fn screen(&self) -> Screen {
        match self {
            Self::Hidden { .. } => Screen::Hidden,
            Self::Desktop { .. } => Screen::Desktop,
        }
    }

    pub(crate) fn admit(&self, caller: &Caller) -> Answer<()> {
        match self {
            Self::Hidden { owner, .. } if owner != caller => {
                Err(TandemError::Denied(t!(L10N, "tandem-error-display-owner")))
            }
            _ => Ok(()),
        }
    }

    pub(crate) fn held(&self, caller: &Caller) -> Option<Level> {
        match self {
            Self::Hidden { .. } => Some(Level::Use),
            Self::Desktop { access } => access.held(caller),
        }
    }

    pub(crate) async fn require(
        &self,
        caller: &Caller,
        level: Level,
        connection: &Connection,
    ) -> Answer<()> {
        match self {
            Self::Hidden { .. } => Ok(()),
            Self::Desktop { access } => access.require(caller, level, connection).await,
        }
    }

    fn launch_of(&self, window: &Window) -> Option<Arc<Launch>> {
        match self {
            Self::Hidden { .. } => None,
            Self::Desktop { access } => access.launches.launch_of(window.pid),
        }
    }

    pub(crate) fn scoped(&self, caller: &Caller, window: &Window) -> bool {
        window.away
            && (matches!(self,Self::Desktop{access} if access.shared_window(caller,window.id))
                || self
                    .launch_of(window)
                    .is_some_and(|launch| launch.owner == *caller))
    }

    pub(crate) fn handle_of(&self, caller: &Caller, window: &Window) -> String {
        match self {
            Self::Hidden { handle, .. } => handle.clone(),
            Self::Desktop { .. } => self
                .launch_of(window)
                .filter(|launch| launch.owner == *caller)
                .map(|launch| launch.handle.clone())
                .unwrap_or_default(),
        }
    }

    fn check(&self, requested: &str) -> Answer<()> {
        match self {
            Self::Hidden { handle, .. } if handle != requested => Err(TandemError::NotFound(t!(
                L10N,
                "tandem-error-display-handle",
                handle = handle.as_str(),
                requested = requested
            ))),
            _ => Ok(()),
        }
    }

    fn started(&self, handle: &str, caller: &Caller) -> Answer<Option<Arc<Launch>>> {
        self.check(handle)?;
        match self {
            Self::Hidden { .. } => Ok(None),
            Self::Desktop { access } => access.launches.by_handle(handle, caller).map(Some),
        }
    }

    fn belongs(&self, launch: &Option<Arc<Launch>>, window: &Window) -> bool {
        match launch {
            None => true,
            Some(launch) => self
                .launch_of(window)
                .is_some_and(|own| Arc::ptr_eq(&own, launch)),
        }
    }

    pub(crate) fn windows_of(
        &self,
        handle: &str,
        caller: &Caller,
        windows: &Windows,
    ) -> Answer<Vec<Window>> {
        let launch = self.started(handle, caller)?;
        Ok(windows
            .listed()
            .into_iter()
            .filter(|window| self.belongs(&launch, window))
            .collect())
    }

    pub(crate) async fn wait_for_window(
        &self,
        handle: &str,
        caller: &Caller,
        timeout: Duration,
        windows: &Windows,
    ) -> Answer<Window> {
        let launch = self.started(handle, caller)?;
        let ended = async {
            match &launch {
                Some(launch) => launch.gone().await,
                None => future::pending().await,
            }
        };
        windows
            .wait_for(|window| self.belongs(&launch, window), timeout, ended)
            .await
    }

    pub(crate) async fn launch(
        &self,
        caller: &Caller,
        process: &OwnedFd,
        program: &OwnedFd,
    ) -> Answer<String> {
        match self {
            Self::Hidden { .. } => Err(TandemError::InvalidArgs(t!(
                L10N,
                "tandem-error-display-run"
            ))),
            Self::Desktop { access } => Ok(access
                .launches
                .launch(caller.clone(), process, program)
                .await?
                .handle
                .clone()),
        }
    }

    pub(crate) async fn stop(&self, handle: &str, caller: &Caller) -> Answer<()> {
        match (self, self.started(handle, caller)?) {
            (Self::Desktop { access }, Some(launch)) => access.launches.stop(&launch).await,
            _ => kill_program(),
        }
    }
}

fn kill_program() -> Answer<()> {
    let own = cgroup_of("self").expect("every process is in a cgroup");
    let parent = own.rsplit_once('/').map_or("", |(parent, _)| parent);
    OpenOptions::new()
        .append(true)
        .open(format!("/sys/fs/cgroup{parent}/program/cgroup.kill"))?
        .write_all(b"1")?;
    Ok(())
}
