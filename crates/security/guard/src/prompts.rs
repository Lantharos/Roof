use std::collections::HashMap;
use std::io::Read;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use kestrel_protocols::shortcuts::client::kestrel_shortcut_inhibit_request_v1::KestrelShortcutInhibitRequestV1;
use luft_identity::caller::{self, Caller};
use luft_identity::program;
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use zbus::OwnedVariant;
use zbus::proxy;

use crate::service::{OnScreen, Shown};
use crate::wayland::{Asked, Error};

const TABLE: &str = "gnome";
const SHORTCUTS_INHIBITOR: &str = "shortcuts-inhibitor";
const GRANTED: &str = "GRANTED";
const DENIED: &str = "DENIED";
const OWN_APPS: &str = "com.lantharos.";

#[proxy(
    interface = "org.freedesktop.impl.portal.PermissionStore",
    default_service = "org.freedesktop.impl.portal.PermissionStore",
    default_path = "/org/freedesktop/impl/portal/PermissionStore"
)]
trait PermissionStore {
    fn lookup(
        &self,
        table: &str,
        id: &str,
    ) -> zbus::Result<(HashMap<String, Vec<String>>, OwnedVariant)>;

    fn set_permission(
        &self,
        table: &str,
        create: bool,
        id: &str,
        app: &str,
        permissions: &[&str],
    ) -> zbus::Result<()>;
}

struct Showing {
    request: KestrelShortcutInhibitRequestV1,
    child: Child,
    exited: OwnedFd,
    remembered_as: Option<String>,
    _shown: Shown,
}

pub(crate) struct Prompts {
    program: PathBuf,
    bus: zbus::Connection,
    showing: Vec<Showing>,
    on_screen: OnScreen,
}

fn own_app(asked: &Asked) -> bool {
    if !asked.app_id.starts_with(OWN_APPS) {
        return false;
    }
    let Some(pid) = Pid::from_raw(asked.pid as i32) else {
        return false;
    };
    let Ok(fd) = pidfd_open(pid, PidfdFlags::empty()) else {
        return false;
    };
    matches!(caller::sandboxed(fd.as_fd()), Caller::You)
        && program::of_process(fd.as_fd()).is_some()
}

fn answer(request: &KestrelShortcutInhibitRequestV1, allow: bool) {
    if allow {
        request.allow();
    } else {
        request.deny();
    }
    request.destroy();
}

impl Prompts {
    pub(crate) fn new(program: PathBuf, bus: zbus::Connection, on_screen: OnScreen) -> Self {
        Self {
            program,
            bus,
            showing: Vec::new(),
            on_screen,
        }
    }

    pub(crate) fn exited_fds(&self) -> impl Iterator<Item = BorrowedFd<'_>> {
        self.showing.iter().map(|showing| showing.exited.as_fd())
    }

    pub(crate) fn ask(&mut self, asked: Asked) -> Result<(), Error> {
        if own_app(&asked) {
            answer(&asked.request, true);
            return Ok(());
        }
        let remembered_as = (!asked.app_id.is_empty()).then(|| format!("{}.desktop", asked.app_id));
        if let Some(allow) = remembered_as
            .as_deref()
            .and_then(|app| self.remembered(app))
        {
            answer(&asked.request, allow);
            return Ok(());
        }
        let child = Command::new(&self.program)
            .args(["shortcuts", &asked.app_id, &asked.title])
            .stdout(Stdio::piped())
            .spawn()?;
        let exited = pidfd_open(Pid::from_child(&child), PidfdFlags::empty())?;
        self.showing.push(Showing {
            request: asked.request,
            child,
            exited,
            remembered_as,
            _shown: self.on_screen.show(),
        });
        Ok(())
    }

    pub(crate) fn cancel(&mut self, request: &KestrelShortcutInhibitRequestV1) {
        self.showing.retain_mut(|showing| {
            let gone = showing.request == *request;
            if gone {
                let _ = showing.child.kill();
                let _ = showing.child.wait();
                request.destroy();
            }
            !gone
        });
    }

    pub(crate) fn reap(&mut self) {
        let ended: Vec<Showing> = self
            .showing
            .extract_if(.., |showing| {
                matches!(showing.child.try_wait(), Ok(Some(_)))
            })
            .collect();
        for mut ended in ended {
            let mut said = String::new();
            if let Some(mut stdout) = ended.child.stdout.take() {
                let _ = stdout.read_to_string(&mut said);
            }
            let allow = serde_json::from_str::<serde_json::Value>(&said)
                .ok()
                .and_then(|said| said["allow"].as_bool());
            answer(&ended.request, allow == Some(true));
            if let (Some(app), Some(allow)) = (&ended.remembered_as, allow) {
                self.remember(app, allow);
            }
        }
    }

    fn remembered(&self, app: &str) -> Option<bool> {
        let store = zbus::block_on(PermissionStoreProxy::new(&self.bus)).ok()?;
        let (apps, _) = zbus::block_on(store.lookup(TABLE, SHORTCUTS_INHIBITOR)).ok()?;
        Some(apps.get(app)?.first()? == GRANTED)
    }

    fn remember(&self, app: &str, allow: bool) {
        let grant = if allow { GRANTED } else { DENIED };
        let saved = zbus::block_on(async {
            PermissionStoreProxy::new(&self.bus)
                .await?
                .set_permission(TABLE, true, SHORTCUTS_INHIBITOR, app, &[grant])
                .await
        });
        if let Err(error) = saved {
            eprintln!("guard: couldn't remember the answer for {app}: {error}");
        }
    }
}
