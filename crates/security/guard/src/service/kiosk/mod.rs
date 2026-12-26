mod shown;

use std::env;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_channel::{Receiver, Sender};
use async_process::Command;
use futures_lite::{StreamExt, future};
use serde_json::json;
use zbus::{Connection, Proxy, proxy::MethodFlags};

use super::Showing;
use crate::permissions::Following;
use crate::screensaver::Shield;
use crate::wayland::Error;

const NAME: &str = "com.lantharos.Kiosk1";
const PATH: &str = "/com/lantharos/Kiosk1";

pub(crate) fn kiosk() -> bool {
    env::var_os("KESTREL_KIOSK").is_some()
}

#[derive(Clone)]
pub(crate) struct Visitor {
    windows: Arc<shown::Windows>,
    admin: Sender<()>,
    reset: Sender<()>,
}

impl Visitor {
    pub(crate) fn update(&self, windows: isize, admin: bool, reset: bool) {
        if windows != 0 {
            self.windows.changed(windows);
        }
        if admin {
            let _ = self.admin.try_send(());
        }
        if reset {
            let _ = self.reset.try_send(());
        }
    }
}

pub(super) fn start(
    bus: Connection,
    system: Connection,
    showing: Arc<Showing>,
    shield: Arc<Shield>,
) -> zbus::Result<(Visitor, Following)> {
    let (admin, requests) = async_channel::bounded(1);
    let (reset, idle) = async_channel::bounded(1);
    let windows = Arc::new(shown::Windows::default());
    let visitor = Visitor {
        windows: windows.clone(),
        admin: admin.clone(),
        reset,
    };
    let policy = env::var("KESTREL_KIOSK")
        .ok()
        .map(|v| serde_json::from_str(&v))
        .transpose()
        .map_err(|e| zbus::Error::Failure(e.to_string()))?;
    let runtime = Session {
        system,
        bus,
        showing,
        shield,
        kiosk: policy.is_some(),
        settings: AtomicBool::default(),
    };
    let following = Box::pin(async move {
        let display = async {
            if let Some(policy) = policy {
                future::zip(
                    shown::confirm_startup(windows.clone()),
                    shown::keep_open(policy, windows),
                )
                .await;
            }
        };
        future::zip(
            display,
            future::zip(
                runtime.choices(requests),
                future::zip(runtime.arrivals(admin), runtime.expire(idle)),
            ),
        )
        .await;
    });
    Ok((visitor, following))
}

struct Session {
    system: Connection,
    bus: Connection,
    showing: Arc<Showing>,
    shield: Arc<Shield>,
    kiosk: bool,
    settings: AtomicBool,
}

impl Session {
    async fn expire(&self, idle: Receiver<()>) {
        while idle.recv().await.is_ok() {
            if self.kiosk
                && !self.settings.load(Ordering::Acquire)
                && let Err(error) = self.ask("Restart").await
            {
                eprintln!("guard: couldn't start the kiosk over: {error}");
            }
        }
    }

    async fn arrivals(&self, admin: Sender<()>) {
        let proxy = match Proxy::new(&self.system, NAME, PATH, NAME).await {
            Ok(proxy) => proxy,
            Err(error) => {
                eprintln!("guard: couldn't follow administrator keys: {error}");
                return;
            }
        };
        let Ok(mut arrivals) = proxy.receive_signal("AdministratorArrived").await else {
            return;
        };
        while arrivals.next().await.is_some() {
            if let Ok(login) = Proxy::new(
                &self.system,
                "org.freedesktop.login1",
                "/org/freedesktop/login1/session/auto",
                "org.freedesktop.login1.Session",
            )
            .await
                && login.get_property::<bool>("Active").await == Ok(true)
            {
                let _ = admin.try_send(());
            }
        }
    }

    async fn ask(&self, method: &str) -> zbus::Result<()> {
        Proxy::new(&self.system, NAME, PATH, NAME)
            .await?
            .call_with_flags::<_, _, ()>(method, MethodFlags::ALLOW_INTERACTIVE_AUTH, &())
            .await?;
        Ok(())
    }

    async fn choices(&self, requests: Receiver<()>) {
        while requests.recv().await.is_ok() {
            if !self.shield.locked()
                && let Err(error) = self.offer().await
            {
                eprintln!("guard: administrator action: {error}");
            }
            let _ = requests.try_recv();
        }
    }

    async fn offer(&self) -> Result<(), Error> {
        self.ask("Authorize").await?;
        if self.shield.locked() {
            return Ok(());
        }
        let details = json!({"kind":"administrator", "kiosk":self.kiosk});
        let answer = future::race(
            self.showing
                .show("administrator", &["dialog"], Some(&details)),
            async {
                self.shield.wait_for_lock().await;
                self.showing.cancel("administrator");
                Ok(serde_json::Value::Null)
            },
        )
        .await?;
        match answer["action"].as_str() {
            Some("restart") if self.kiosk => self.ask("Restart").await?,
            Some("leave") if self.kiosk => self.ask("Leave").await?,
            Some("settings") => self.open_settings().await?,
            Some("logout") if !self.kiosk => {
                self.bus
                    .call_method(
                        Some("org.gnome.SessionManager"),
                        "/org/gnome/SessionManager",
                        Some("org.gnome.SessionManager"),
                        "Logout",
                        &(0u32,),
                    )
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }

    async fn open_settings(&self) -> Result<(), Error> {
        self.ask("Unlock").await?;
        self.settings.store(true, Ordering::Release);
        let result = Command::new("settings").status().await;
        self.settings.store(false, Ordering::Release);
        self.ask("Lock").await?;
        if self.kiosk {
            self.ask("Restart").await?;
        }
        result?;
        Ok(())
    }
}
