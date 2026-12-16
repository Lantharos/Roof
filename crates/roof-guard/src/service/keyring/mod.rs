mod callers;
mod channel;
mod dialog;
mod pinentry;
mod prompter;
mod queue;
mod request;

use std::path::PathBuf;
use std::sync::Arc;

use zbus::Connection;

pub(crate) use queue::Prompts;

use crate::screensaver::Shield;

const NAME: &str = "com.lantharos.Kestrel";

/// Asks for the passwords and confirmations Luft Keyring and luft-pinentry
/// need, one prompt at a time, under the name both of them call.
pub(crate) async fn serve(
    bus: &Connection,
    prompt: PathBuf,
    shield: Arc<Shield>,
) -> zbus::Result<Prompts> {
    let (queue, prompts) = queue::Queue::new(prompt, shield);
    let server = bus.object_server();
    server
        .at(prompter::PATH, prompter::Prompter(queue.clone()))
        .await?;
    server.at(pinentry::PATH, pinentry::Pinentry(queue)).await?;
    bus.request_name(NAME).await?;
    Ok(prompts)
}
