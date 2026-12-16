mod access;
mod activation;
mod capture;
mod dialogs;
pub(crate) mod idle;
mod keyring;
mod polkit;
mod shortcuts;
mod showing;

use std::path::PathBuf;
use std::sync::Arc;

pub(crate) use showing::{OnScreen, Showing, Shown};

use crate::permissions::{self, Shared};

const NAME: &str = "com.lantharos.Roof";

pub(crate) struct Served {
    pub(crate) system: Option<zbus::Connection>,
    pub(crate) keyring: Option<keyring::Prompts>,
    pub(crate) following: permissions::Following,
}

/// Serves Roof's prompts on the session bus, and polkit's agent on the
/// system bus through the connection it gives back.
pub(crate) async fn serve(
    bus: &zbus::Connection,
    prompt: PathBuf,
    shared: &Shared,
) -> zbus::Result<Served> {
    let shield = shared.shield.clone();
    let showing = Arc::new(Showing::new(
        prompt.clone(),
        shield.clone(),
        shared.on_screen.clone(),
    ));
    let server = bus.object_server();
    server.at(activation::PATH, activation::Activation).await?;
    server
        .at(capture::PATH, capture::Capture(showing.clone()))
        .await?;
    server
        .at(
            access::PATH,
            access::Access {
                showing: showing.clone(),
                focus: shared.focus.clone(),
                open: Default::default(),
            },
        )
        .await?;
    server
        .at(dialogs::PATH, dialogs::Dialogs(showing.clone()))
        .await?;
    server
        .at(shortcuts::PATH, shortcuts::Shortcuts(showing.clone()))
        .await?;
    server.at(idle::PATH, idle::Idle).await?;
    bus.request_name(NAME).await?;
    let keyring = keyring::serve(bus, prompt, shield, shared.on_screen.clone())
        .await
        .inspect_err(|error| eprintln!("guard: keyring prompts can't be shown: {error}"))
        .ok();
    let system = match polkit::register(showing.clone()).await {
        Ok(system) => Some(system),
        Err(error) => {
            eprintln!("guard: polkit's agent isn't running: {error}");
            zbus::Connection::system().await.ok()
        }
    };
    let following = permissions::serve(bus, system.as_ref(), showing, shared).await?;
    Ok(Served {
        system,
        keyring,
        following,
    })
}
