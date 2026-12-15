mod access;
mod activation;
mod callers;
mod capture;
mod dialogs;
mod ending;
pub(crate) mod idle;
mod polkit;
mod showing;

use std::path::PathBuf;
use std::sync::Arc;

use showing::Showing;

use crate::screensaver::Shield;

const NAME: &str = "com.lantharos.Roof";

/// Serves Roof's prompts on the session bus, and polkit's agent on the
/// system bus through the connection it gives back.
pub(crate) async fn serve(
    bus: &zbus::Connection,
    prompt: PathBuf,
    session: PathBuf,
    shield: Arc<Shield>,
) -> zbus::Result<Option<zbus::Connection>> {
    let showing = Arc::new(Showing::new(prompt, shield.clone()));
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
        .at(ending::PATH, ending::EndSessionDialog::new(session, shield))
        .await?;
    bus.request_name(NAME).await?;
    Ok(polkit::register(showing)
        .await
        .inspect_err(|error| eprintln!("roof-guard: polkit's agent isn't running: {error}"))
        .ok())
}
