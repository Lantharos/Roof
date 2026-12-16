use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use async_lock::OnceCell;
use i18n::t;
use luft_identity::caller::{self, Caller};
use luft_identity::permissions::{self, WINDOW_CAPTURE, YES};
use serde_json::json;
use zbus::fdo::DBusProxy;
use zbus::message::Header;
use zbus::names::BusName;
use zbus::{Connection, DBusError, interface};

use super::asking::{Asking, left_bus};
use super::policy::recording_allowed;
use super::sharing::now;

pub(crate) const PATH: &str = "/com/lantharos/Roof/WindowCapture";

#[derive(DBusError, Debug)]
#[zbus(prefix = "com.lantharos.Roof.WindowCapture.Error")]
pub(crate) enum Refusal {
    #[zbus(error)]
    ZBus(zbus::Error),
    Denied(String),
    Failed(String),
}

/// Lets an app ask once to record the windows it picks and show notes over
/// full-screen games. The app is named by its sandbox, never by itself.
pub(crate) struct WindowCapture {
    asking: Arc<Asking>,
    waiting: Mutex<HashMap<String, Arc<OnceCell<bool>>>>,
    declined: Mutex<HashSet<String>>,
}

impl WindowCapture {
    pub(crate) fn new(asking: Arc<Asking>) -> Self {
        Self {
            asking,
            waiting: Mutex::default(),
            declined: Mutex::default(),
        }
    }

    async fn ask(&self, connection: &Connection, app: &str, sender: &str) -> Result<bool, Refusal> {
        let asked = json!({ "kind": "window-capture", "appId": app });
        let said = self
            .asking
            .show_until(&asked, left_bus(connection, sender))
            .await
            .map_err(zbus::Error::from)?;
        let allowed = said.is_some_and(|said| said["allow"] == true);
        if allowed {
            let since = now().to_string();
            permissions::set_values(connection, &WINDOW_CAPTURE, app, &[YES, &since]).await?;
        } else {
            self.decline(connection, sender).await;
        }
        Ok(allowed)
    }

    async fn decline(&self, connection: &Connection, sender: &str) {
        let bus = DBusProxy::new(connection).await.ok();
        let mut present = HashSet::new();
        let known: Vec<String> = self.declined().iter().cloned().collect();
        for name in known {
            let alive = match (&bus, BusName::try_from(name.as_str())) {
                (Some(bus), Ok(owner)) => bus.name_has_owner(owner).await.unwrap_or(false),
                _ => false,
            };
            if alive {
                present.insert(name);
            }
        }
        present.insert(sender.to_owned());
        *self.declined() = present;
    }

    fn declined(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.declined.lock().expect("never poisoned")
    }
}

#[interface(name = "com.lantharos.Roof.WindowCapture")]
impl WindowCapture {
    async fn request_access(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(), Refusal> {
        let app = match caller::of_sender(connection, &header).await {
            Caller::You => return Ok(()),
            Caller::Unknown => {
                return Err(Refusal::Denied(t!(
                    crate::L10N,
                    "window-capture-error-unknown-app"
                )));
            }
            Caller::App(app) => app,
        };
        if !recording_allowed() {
            return Err(Refusal::Denied(t!(
                crate::L10N,
                "window-capture-error-managed"
            )));
        }
        if permissions::allowed(connection, &WINDOW_CAPTURE, &app).await {
            return Ok(());
        }
        let sender = header.sender().map(ToString::to_string).unwrap_or_default();
        if self.declined().contains(&sender) {
            return Err(Refusal::Denied(t!(
                crate::L10N,
                "window-capture-error-declined"
            )));
        }
        let waiting = self
            .waiting
            .lock()
            .expect("never poisoned")
            .entry(app.clone())
            .or_default()
            .clone();
        let allowed = waiting
            .get_or_try_init(|| self.ask(connection, &app, &sender))
            .await
            .copied();
        self.waiting.lock().expect("never poisoned").remove(&app);
        match allowed? {
            true => Ok(()),
            false => Err(Refusal::Denied(t!(
                crate::L10N,
                "window-capture-error-not-allowed"
            ))),
        }
    }
}
