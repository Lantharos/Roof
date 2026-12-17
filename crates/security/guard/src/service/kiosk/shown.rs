use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use async_io::{Async, Timer};
use async_process::Command;
use event_listener::Event;
use gio::glib::VariantDict;
use gio::prelude::*;
use gio::{AppInfo, AppLaunchContext};
use rustix::process::{Pid, PidfdFlags, pidfd_open};
use serde_json::Value;

use crate::wayland::Error;

const BROWSER: &str = "/usr/share/luft/preinstall/net.imput.helium.AppImage";
const SHORT_RUN: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(crate) struct Windows {
    count: AtomicIsize,
    empty: Event,
}

impl Windows {
    pub(crate) fn changed(&self, change: isize) {
        if self.count.fetch_add(change, Ordering::Release) == -change && change < 0 {
            self.empty.notify(usize::MAX);
        }
    }

    async fn wait_until_closed(&self) {
        loop {
            let closed = self.empty.listen();
            if self.count.load(Ordering::Acquire) == 0 {
                return;
            }
            closed.await;
        }
    }
}

fn launch(id: &str) -> Result<Option<Pid>, Error> {
    let desktop = format!("{id}.desktop");
    let app = AppInfo::all()
        .into_iter()
        .find(|app| app.id().as_deref() == Some(&desktop))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, desktop))?;
    let pid = Arc::new(AtomicI32::default());
    let launched = pid.clone();
    let context = AppLaunchContext::new();
    context.connect_launched(move |_, _, info| {
        if let Ok(Some(id)) = VariantDict::new(Some(info)).lookup::<i32>("pid") {
            launched.store(id, Ordering::Relaxed);
        }
    });
    app.launch(&[], Some(&context))?;
    Ok(Pid::from_raw(pid.load(Ordering::Relaxed)))
}

async fn show(policy: &Value) -> Result<(), Error> {
    if let Some(site) = policy["site"].as_str() {
        Command::new(BROWSER)
            .args([
                "--kiosk",
                "--incognito",
                "--no-first-run",
                "--noerrdialogs",
                "--disable-session-crashed-bubble",
                site,
            ])
            .status()
            .await?;
    } else if let Some(id) = policy["app"].as_str() {
        let id = id.to_owned();
        if let Some(pid) = blocking::unblock(move || launch(&id)).await? {
            let fd = pidfd_open(pid, PidfdFlags::empty())?;
            Async::new(fd)?.readable().await?;
        }
    }
    Ok(())
}

pub(super) async fn keep_open(policy: Value, windows: Arc<Windows>) {
    loop {
        windows.wait_until_closed().await;
        let started = Instant::now();
        if let Err(error) = show(&policy).await {
            eprintln!("guard: could not start kiosk: {error}");
        }
        let delay = if started.elapsed() < SHORT_RUN {
            SHORT_RUN
        } else {
            Duration::from_millis(250)
        };
        Timer::after(delay).await;
    }
}
