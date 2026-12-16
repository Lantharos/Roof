mod access;
mod activation;
mod callers;
mod capture;
mod dialogs;
mod ending;
pub(crate) mod idle;
mod keyring;
mod polkit;
mod showing;

use std::path::PathBuf;
use std::sync::Arc;

use showing::Showing;

use crate::screensaver::Shield;

const NAME: &str = "com.lantharos.Roof";

pub(crate) struct Served {
    pub(crate) system: Option<zbus::Connection>,
    pub(crate) keyring: Option<keyring::Prompts>,
}

/// Serves Roof's prompts on the session bus, and polkit's agent on the
/// system bus through the connection it gives back.
pub(crate) async fn serve(
    bus: &zbus::Connection,
    prompt: PathBuf,
    session: PathBuf,
    shield: Arc<Shield>,
) -> zbus::Result<Served> {
    let showing = Arc::new(Showing::new(prompt.clone(), shield.clone()));
    let server = bus.object_server();
    server.at(activation::PATH, activation::Activation).await?;
    server
        .at(capture::PATH, capture::Capture(showing.clone()))
        .await?;
    server
        .at(access::PATH, access::Access(showing.clone()))
        .await?;
    server
        .at(dialogs::PATH, dialogs::Dialogs(showing.clone()))
        .await?;
    server.at(idle::PATH, idle::Idle).await?;
    server
        .at(
            ending::PATH,
            ending::EndSessionDialog::new(session, shield.clone()),
        )
        .await?;
    bus.request_name(NAME).await?;
    let keyring = keyring::serve(bus, prompt, shield)
        .await
        .inspect_err(|error| eprintln!("roof-guard: keyring prompts can't be shown: {error}"))
        .ok();
    let system = polkit::register(showing)
        .await
        .inspect_err(|error| eprintln!("roof-guard: polkit's agent isn't running: {error}"))
        .ok();
    Ok(Served { system, keyring })
}
