use std::collections::HashMap;
use std::os::fd::AsFd;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use i18n::t;
use luft_identity::{
    caller::{self, Caller},
    program,
};
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use serde::Deserialize;
use zbus::{
    Connection,
    fdo::{self, DBusProxy},
    message::Header,
    names::BusName,
};

const APPS: [&str; 2] = ["/usr/lib/luft/apps", "/usr/lib/sabine"];

#[derive(Deserialize, Clone, PartialEq)]
pub(super) struct Focus {
    app: String,
    pid: u32,
}

#[derive(Default)]
pub(super) struct Admission {
    pub focus: Mutex<Option<Focus>>,
    recent: Mutex<HashMap<String, Vec<Instant>>>,
}

fn denied() -> fdo::Error {
    fdo::Error::AccessDenied(t!(crate::L10N, "send-foreground"))
}

impl Admission {
    pub async fn check(&self, bus: &Connection, header: &Header<'_>) -> fdo::Result<String> {
        let sender = header.sender().ok_or_else(denied)?;
        let credentials = DBusProxy::new(bus)
            .await?
            .get_connection_credentials(BusName::Unique(sender.to_owned()))
            .await?;
        let caller = credentials.process_fd().ok_or_else(denied)?.as_fd();
        let focus = self
            .focus
            .lock()
            .expect("focus")
            .clone()
            .ok_or_else(denied)?;
        let app = focus.app.trim_end_matches(".desktop");
        let allowed = match caller::sandboxed(caller) {
            Caller::App(id) => Pid::from_raw(focus.pid as i32)
                .and_then(|pid| pidfd_open(pid, PidfdFlags::empty()).ok())
                .is_some_and(|pidfd| caller::sandboxed(pidfd.as_fd()) == Caller::App(id)),
            Caller::You => {
                caller::pid_of(caller) == Some(focus.pid)
                    || (app.starts_with("com.lantharos.")
                        && !app.contains('/')
                        && program::of_process(caller).is_some_and(|program| {
                            APPS.iter()
                                .any(|apps| program.path().starts_with(Path::new(apps).join(app)))
                        }))
            }
            Caller::Unknown => false,
        };
        if !allowed {
            return Err(denied());
        }
        let mut recent = self.recent.lock().expect("rate limits");
        let now = Instant::now();
        recent.retain(|_, times| {
            times.retain(|when| now.duration_since(*when) < Duration::from_secs(60));
            !times.is_empty()
        });
        let times = recent.entry(app.to_owned()).or_default();
        if times.len() >= 5 {
            return Err(fdo::Error::AccessDenied(t!(crate::L10N, "send-rate-limit")));
        }
        times.push(now);
        Ok(app.to_owned())
    }
}
