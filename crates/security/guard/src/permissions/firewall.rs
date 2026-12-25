use std::collections::HashSet;
use std::sync::Arc;

use futures_lite::StreamExt;
use serde_json::json;
use zbus::{Connection, proxy};

use super::asking::Asking;

#[proxy(
    interface = "com.lantharos.Firewall1",
    default_service = "com.lantharos.Firewall1",
    default_path = "/com/lantharos/Firewall1"
)]
trait Firewall {
    #[zbus(property)]
    fn waiting(&self) -> zbus::Result<Vec<(String, String, u32)>>;

    #[zbus(allow_interactive_auth)]
    fn set_app_access(&self, kind: &str, id: &str, access: &str) -> zbus::Result<()>;
}

type Listener = (String, String);

/// Asks the person, one app at a time, whenever one of their apps starts
/// listening for connections from other devices, and tells the firewall.
pub(crate) async fn follow(system: Connection, asking: Arc<Asking>) {
    if let Err(error) = keep_asking(&system, &asking).await {
        eprintln!("guard: apps listening on the network can't be asked about: {error}");
    }
}

async fn keep_asking(system: &Connection, asking: &Asking) -> zbus::Result<()> {
    let firewall = FirewallProxy::new(system).await?;
    let mut changes = firewall.receive_waiting_changed().await;
    let mut answered: HashSet<Listener> = HashSet::new();
    let uid = rustix::process::getuid().as_raw();
    loop {
        let waiting: HashSet<Listener> = firewall
            .waiting()
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, _, owner)| *owner == uid)
            .map(|(kind, id, _)| (kind, id))
            .collect();
        answered.retain(|listener| waiting.contains(listener));
        let Some(listener) = waiting
            .into_iter()
            .find(|listener| !answered.contains(listener))
        else {
            if changes.next().await.is_none() {
                return Ok(());
            }
            continue;
        };
        let asked = json!({ "kind": "firewall", "listener": listener.0, "id": listener.1 });
        let kept = match asking.show(&asked).await {
            Ok(said) => {
                let access = if said["allow"] == true {
                    "home"
                } else {
                    "blocked"
                };
                firewall
                    .set_app_access(&listener.0, &listener.1, access)
                    .await
            }
            Err(error) => Err(error.into()),
        };
        if let Err(error) = kept {
            eprintln!("guard: what {} may do wasn't kept: {error}", listener.1);
        }
        answered.insert(listener);
    }
}
