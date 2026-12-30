use std::collections::HashMap;
use std::fs;
use std::os::fd::AsFd;

use luft_identity::caller::{self, Caller};
use luft_identity::program;
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use serde::Serialize;

pub(super) type Props = HashMap<String, String>;

pub(super) const SEC_PID: &str = "pipewire.sec.pid";
const PORTAL_APP: &str = "pipewire.access.portal.app_id";
const CLIENT_API: &str = "client.api";
const PULSE: &str = "pipewire-pulse";
const NAME: &str = "application.name";

/// Who an app is, as far as it can be told: its app ID, or a name with
/// whether it was checked or only what the app says about itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Who {
    pub(super) app: String,
    pub(super) name: String,
    pub(super) verified: bool,
    #[serde(skip)]
    pub(super) pid: Option<u32>,
}

impl Who {
    pub(super) fn app(app: &str) -> Self {
        Self {
            app: app.to_owned(),
            name: String::new(),
            verified: true,
            pid: None,
        }
    }

    fn reported(props: &Props) -> Self {
        Self {
            app: String::new(),
            name: props.get(NAME).cloned().unwrap_or_default(),
            verified: false,
            pid: None,
        }
    }
}

/// Names the PipeWire client behind a stream. The portal's app ID and the
/// socket's process are set by PipeWire; everything a client says about
/// itself, as every client of the PulseAudio server does, is only reported.
pub(super) fn identify(props: &Props) -> Who {
    if let Some(app) = props.get(PORTAL_APP).filter(|app| !app.is_empty()) {
        return Who::app(app);
    }
    if props.get(CLIENT_API).is_some_and(|api| api == PULSE) {
        return Who::reported(props);
    }
    let Some(pid) = props.get(SEC_PID).and_then(|pid| pid.parse().ok()) else {
        return Who::reported(props);
    };
    let Some(found) = process(pid) else {
        return Who::reported(props);
    };
    Who {
        pid: Some(pid),
        ..found
    }
}

fn process(pid: u32) -> Option<Who> {
    let pidfd = pidfd_open(Pid::from_raw(pid as i32)?, PidfdFlags::empty()).ok()?;
    match caller::sandboxed(pidfd.as_fd()) {
        Caller::App(app) => Some(Who::app(&app)),
        Caller::You => {
            let program = program::installed_path(pidfd.as_fd())
                .or_else(|| fs::read_link(format!("/proc/{pid}/exe")).ok())?;
            Some(match adler_apps::app_running(&program) {
                Some(app) => Who::app(&app),
                None => Who {
                    app: String::new(),
                    name: program.file_name()?.to_string_lossy().into_owned(),
                    verified: true,
                    pid: None,
                },
            })
        }
        Caller::Unknown => None,
    }
}
