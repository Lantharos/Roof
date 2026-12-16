use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use futures_lite::future;
use zbus::Connection;

use crate::permissions::Shared;
use crate::screensaver;

pub(crate) struct Buses {
    pub(crate) session: Connection,
    pub(crate) system: Option<Connection>,
}

/// Serves Roof on the session bus, and polkit's agent on the system bus, from
/// a thread of their own that runs their connections, and the keyring's
/// prompts, for as long as the guard lives.
pub(crate) fn serve(shared: Shared, prompt: PathBuf) -> zbus::Result<Buses> {
    let (served, ready) = mpsc::channel();
    thread::Builder::new()
        .name("guard-bus".into())
        .spawn(move || {
            zbus::block_on(async {
                let buses = async {
                    let bus =
                        screensaver::serve(shared.requests.clone(), shared.shield.clone()).await?;
                    let served = crate::service::serve(&bus, prompt, &shared).await?;
                    let buses = Buses {
                        session: bus,
                        system: served.system,
                    };
                    zbus::Result::Ok((buses, served.keyring, served.following))
                };
                let (buses, keyring, following) = match buses.await {
                    Ok((buses, keyring, following)) => (buses, keyring, following),
                    Err(error) => {
                        let _ = served.send(Err(error));
                        return;
                    }
                };
                if served.send(Ok(buses)).is_err() {
                    return;
                }
                let prompting = async {
                    match keyring {
                        Some(keyring) => keyring.run().await,
                        None => future::pending().await,
                    }
                };
                future::zip(prompting, following).await;
            })
        })
        .map_err(|error| zbus::Error::Failure(error.to_string()))?;
    ready
        .recv()
        .map_err(|_| zbus::Error::Failure("the bus thread stopped".into()))?
}
