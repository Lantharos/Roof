mod asking;
pub(crate) use asking::left_bus;
mod drives;
mod firewall;
mod focus;
mod location;
mod recordings;
mod sharing;
mod windows;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use futures_lite::future;
use zbus::Connection;

pub(crate) use focus::{Focus, Window};
pub(crate) use location::settings_changed as location_settings_changed;
pub(crate) use recordings::Recordings;
pub(crate) use sharing::Sharing;

use crate::requests::Requests;
use crate::screensaver::Shield;
use crate::service::{OnScreen, Showing};

pub(crate) const TANDEM: &str = "/usr/libexec/roof/tandem";

/// What the permission services share with the guard's main thread.
#[derive(Clone)]
pub(crate) struct Shared {
    pub(crate) focus: Arc<Focus>,
    pub(crate) sharing: Arc<Sharing>,
    pub(crate) location_level: Arc<AtomicU32>,
    pub(crate) requests: Requests,
    pub(crate) shield: Arc<Shield>,
    pub(crate) on_screen: OnScreen,
}

impl Shared {
    pub(crate) fn new(requests: Requests, shield: Arc<Shield>) -> Self {
        Self {
            focus: Arc::default(),
            sharing: Arc::new(Sharing::new()),
            location_level: Arc::default(),
            requests,
            shield,
            on_screen: OnScreen::default(),
        }
    }
}

pub(crate) type Following = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Serves what apps ask permission through: recording windows, using
/// drives, knowing the location and taking connections from other devices,
/// and what Settings shows of what is shared. What it gives back follows
/// the services it depends on for as long as it runs.
pub(crate) async fn serve(
    bus: &Connection,
    system: Option<&Connection>,
    showing: Arc<Showing>,
    shared: &Shared,
) -> zbus::Result<Following> {
    let asking = Arc::new(asking::Asking::new(showing));
    let server = bus.object_server();
    let sharing = sharing::Service {
        sharing: shared.sharing.clone(),
        requests: shared.requests.clone(),
    };
    server.at(sharing::PATH, sharing).await?;
    server
        .at(windows::PATH, windows::WindowCapture::new(asking.clone()))
        .await?;
    let drives =
        drives::DriveAccess::new(asking.clone(), shared.focus.clone(), shared.shield.clone());
    server.at(drives::PATH, drives).await?;
    let sessions = future::zip(
        sharing::follow_stored(bus.clone(), shared.sharing.clone(), shared.requests.clone()),
        sharing::follow_owners(bus.clone(), shared.sharing.clone()),
    );
    let Some(system) = system else {
        return Ok(Box::pin(async move {
            sessions.await;
        }));
    };
    let agent = location::Agent {
        session: bus.clone(),
        asking: asking.clone(),
    };
    system.object_server().at(location::PATH, agent).await?;
    shared
        .location_level
        .store(location::allowed_level(), Ordering::Relaxed);
    let system_bus = future::zip(
        location::register(system.clone()),
        firewall::follow(system.clone(), asking),
    );
    Ok(Box::pin(async move {
        future::zip(sessions, system_bus).await;
    }))
}
