use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use futures_lite::{StreamExt, future};
use serde_json::Value;
use zbus::Connection;
use zbus::fdo::{self, DBusProxy};

use crate::service::Showing;

/// Shows the permission prompts, each as `prompt dialog` with what it asks.
pub(crate) struct Asking {
    showing: Arc<Showing>,
    serial: AtomicU64,
}

impl Asking {
    pub(crate) fn new(showing: Arc<Showing>) -> Self {
        Self {
            showing,
            serial: AtomicU64::new(0),
        }
    }

    pub(crate) async fn show(&self, asked: &Value) -> fdo::Result<Value> {
        let request = format!("permission-{}", self.serial.fetch_add(1, Ordering::Relaxed));
        self.showing
            .show(&request, &["dialog", &asked.to_string()], None)
            .await
    }

    /// Shows a prompt until it's answered or `gone` happens first, in which
    /// case it closes and nothing was answered.
    pub(crate) async fn show_until(
        &self,
        asked: &Value,
        gone: impl Future<Output = ()>,
    ) -> fdo::Result<Option<Value>> {
        let request = format!("permission-{}", self.serial.fetch_add(1, Ordering::Relaxed));
        let left = AtomicBool::new(false);
        let asked = asked.to_string();
        let args = ["dialog", asked.as_str()];
        let shown = self.showing.show(&request, &args, None);
        let closed = async {
            gone.await;
            left.store(true, Ordering::Relaxed);
            self.showing.cancel(&request);
            future::pending().await
        };
        let said = future::or(shown, closed).await?;
        Ok((!left.load(Ordering::Relaxed)).then_some(said))
    }
}

/// Resolves once `sender` has left the bus.
pub(crate) async fn left_bus(connection: &Connection, sender: &str) {
    let Ok(bus) = DBusProxy::new(connection).await else {
        return;
    };
    let Ok(changes) = bus
        .receive_name_owner_changed_with_args(&[(0, sender)])
        .await
    else {
        return;
    };
    if let Ok(owner) = zbus::names::BusName::try_from(sender)
        && !bus.name_has_owner(owner).await.unwrap_or(false)
    {
        return;
    }
    let mut changes = pin!(changes);
    while let Some(change) = changes.next().await {
        if change.args().is_ok_and(|args| args.new_owner.is_none()) {
            return;
        }
    }
}
