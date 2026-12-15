mod access;
mod activation;
mod callers;
mod capture;
pub(crate) mod idle;
mod showing;

use std::path::PathBuf;
use std::sync::Arc;

use showing::Showing;

const NAME: &str = "com.lantharos.Roof";

pub(crate) async fn serve(bus: &zbus::Connection, prompt: PathBuf) -> zbus::Result<()> {
    let showing = Arc::new(Showing::new(prompt));
    let server = bus.object_server();
    server.at(activation::PATH, activation::Activation).await?;
    server
        .at(capture::PATH, capture::Capture(showing.clone()))
        .await?;
    server.at(access::PATH, access::Access(showing)).await?;
    server.at(idle::PATH, idle::Idle).await?;
    bus.request_name(NAME).await?;
    Ok(())
}
