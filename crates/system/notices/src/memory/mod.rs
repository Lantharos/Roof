mod closed;
pub(crate) mod units;
pub(crate) mod windows;

use std::fs;
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use i18n::t;
use luft_identity::caller::{self, Caller};
use zbus::message::Header;
use zbus::names::BusName;
use zbus::{Connection, fdo, interface};

use crate::notices::{Action, Notice, Notices};
use units::Holder;
use windows::{Listed, Windows};

pub(crate) const PATH: &str = "/com/lantharos/Roof/Memory";
const WATCHER: &str = "kestrel-settings";
const MEGABYTE: f64 = 1e6;
const GIGABYTE: f64 = 1e9;

struct Warning {
    unit: String,
    id: u32,
}

#[derive(Clone)]
pub(crate) struct Memory {
    notices: Notices,
    windows: Windows,
    warning: Arc<Mutex<Option<Warning>>>,
}

fn watchers() -> Vec<PathBuf> {
    let mut programs = vec![PathBuf::from("/usr/libexec").join(WATCHER)];
    #[cfg(debug_assertions)]
    if let Some(built) = std::env::var_os("KESTREL_LUFT_APPS") {
        programs.push(PathBuf::from(built).join(WATCHER));
    }
    programs
}

async fn admit(header: &Header<'_>, connection: &Connection) -> fdo::Result<()> {
    let denied = || fdo::Error::AccessDenied("Only kestrel-settings can report low memory".into());
    let sender = header.sender().ok_or_else(denied)?;
    let credentials = fdo::DBusProxy::new(connection)
        .await?
        .get_connection_credentials(BusName::from(sender.to_owned()))
        .await?;
    let process = credentials.process_fd().ok_or_else(denied)?;
    let pidfd = process.as_fd();
    if caller::sandboxed(pidfd) != Caller::You {
        return Err(denied());
    }
    let pid = caller::pid_of(pidfd).ok_or_else(denied)?;
    let program = fs::read_link(format!("/proc/{pid}/exe")).map_err(|_| denied())?;
    if watchers().contains(&program) && caller::pid_of(pidfd) == Some(pid) {
        Ok(())
    } else {
        Err(denied())
    }
}

pub(crate) fn size(bytes: u64) -> String {
    let bytes = bytes as f64;
    let (amount, unit) = if bytes >= GIGABYTE {
        (bytes / GIGABYTE, "GB")
    } else {
        (bytes / MEGABYTE, "MB")
    };
    let rounded = (amount * 10.0).round() / 10.0;
    if rounded.fract() == 0.0 {
        format!("{rounded:.0} {unit}")
    } else {
        format!("{rounded:.1} {unit}")
    }
}

pub(crate) fn closed_notice(holder: &Holder, peak: u64) -> Notice {
    let title = holder.name.as_ref().map_or_else(
        || t!(crate::L10N, "oom-container-closed-title"),
        |name| t!(crate::L10N, "oom-app-closed-title", app = name.as_str()),
    );
    let body = if peak > 0 && peak < u64::MAX / 2 {
        t!(crate::L10N, "oom-closed-body-with-size", size = size(peak))
    } else {
        t!(crate::L10N, "oom-closed-body")
    };
    let mut notice = Notice::new(title, body, units::icon(holder));
    notice.system = false;
    notice
}

impl Memory {
    pub(crate) fn new(notices: Notices, windows: Windows) -> Self {
        Self {
            notices,
            windows,
            warning: Arc::default(),
        }
    }

    pub(crate) async fn show_closed(&self, holder: &Holder, peak: u64) {
        self.withdraw_warning().await;
        self.notices.show(closed_notice(holder, peak), 0).await;
    }

    async fn withdraw_warning(&self) {
        let warning = self.warning.lock().expect("never poisoned").take();
        if let Some(warning) = warning {
            self.notices.withdraw(warning.id).await;
        }
    }

    pub(crate) async fn unit_removed(&self, unit: &str) {
        let warned = self
            .warning
            .lock()
            .expect("never poisoned")
            .as_ref()
            .is_some_and(|warning| warning.unit == unit);
        if warned {
            self.withdraw_warning().await;
        }
    }

    pub(crate) fn open_windows(&self) -> &Windows {
        &self.windows
    }
}

fn warning_notice(unit: &str, using: &Holder, bytes: u64, growing: bool) -> Notice {
    let amount = size(bytes);
    let title = match (&using.name, growing) {
        (_, false) => t!(crate::L10N, "memory-low-title"),
        (Some(name), true) => t!(crate::L10N, "memory-growing-title", app = name.as_str()),
        (None, true) => t!(crate::L10N, "memory-growing-container-title"),
    };
    let body = match (&using.name, growing) {
        (_, true) => t!(crate::L10N, "memory-growing-body", size = amount),
        (Some(name), false) => t!(
            crate::L10N,
            "memory-low-app-body",
            app = name.as_str(),
            size = amount
        ),
        (None, false) => t!(crate::L10N, "memory-low-container-body", size = amount),
    };
    let mut notice = Notice::new(title, body, units::icon(using));
    notice.system = false;
    notice.critical = true;
    notice.buttons.push((
        t!(crate::L10N, "memory-low-force-quit"),
        Action::KillUnit(unit.to_owned()),
    ));
    notice
}

#[interface(name = "com.lantharos.Roof.Memory")]
impl Memory {
    async fn running_low(
        &self,
        unit: String,
        app: String,
        name: String,
        bytes: u64,
        growing: bool,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<()> {
        admit(&header, self.notices.bus()).await?;
        self.withdraw_warning().await;
        let using = units::holder(&unit, &app, &name);
        let id = self
            .notices
            .show(warning_notice(&unit, &using, bytes, growing), 0)
            .await;
        *self.warning.lock().expect("never poisoned") = Some(Warning { unit, id });
        Ok(())
    }

    async fn closed(
        &self,
        unit: String,
        app: String,
        name: String,
        bytes: u64,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<()> {
        admit(&header, self.notices.bus()).await?;
        self.show_closed(&units::holder(&unit, &app, &name), bytes)
            .await;
        Ok(())
    }

    #[zbus(property(emits_changed_signal = "invalidates"))]
    async fn windows(
        &self,
        #[zbus(header)] header: Option<Header<'_>>,
    ) -> fdo::Result<Vec<Listed>> {
        let header = header.ok_or_else(|| fdo::Error::AccessDenied("caller is unknown".into()))?;
        caller::refuse_sandboxed(self.notices.bus(), &header).await?;
        Ok(self.windows.listed())
    }
}
