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
use crate::service::OnScreen;

/// Asks for the passwords and confirmations Luft Keyring and luft-pinentry
/// need, one prompt at a time, on Roof’s session bus.
pub(crate) async fn serve(
    bus: &Connection,
    prompt: PathBuf,
    shield: Arc<Shield>,
    on_screen: OnScreen,
) -> zbus::Result<Prompts> {
    let (queue, prompts) = queue::Queue::new(prompt, bus.clone(), shield, on_screen);
    let server = bus.object_server();
    server
        .at(prompter::PATH, prompter::Prompter(queue.clone()))
        .await?;
    server.at(pinentry::PATH, pinentry::Pinentry(queue)).await?;
    Ok(prompts)
}
