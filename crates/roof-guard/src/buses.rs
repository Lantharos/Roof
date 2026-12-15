use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;

use zbus::Connection;

use crate::requests::Requests;
use crate::screensaver::{self, Shield};

pub(crate) struct Buses {
    pub(crate) session: Connection,
    pub(crate) system: Option<Connection>,
}

/// Serves Roof on the session bus, and polkit's agent on the system bus, from
/// a thread of their own that runs their connections for as long as the
/// guard lives.
pub(crate) fn serve(
    requests: Requests,
    shield: Arc<Shield>,
    prompt: PathBuf,
    session: PathBuf,
) -> zbus::Result<Buses> {
    let (served, ready) = mpsc::channel();
    thread::Builder::new()
        .name("roof-guard-bus".into())
        .spawn(move || {
            zbus::block_on(async {
                let buses = async {
                    let bus = screensaver::serve(requests, shield.clone()).await?;
                    let system = crate::service::serve(&bus, prompt, session, shield).await?;
                    zbus::Result::Ok(Buses {
                        session: bus,
                        system,
                    })
                };
                let failed = served.send(buses.await).is_err();
                if !failed {
                    futures_lite::future::pending::<()>().await;
                }
            })
        })
        .map_err(|error| zbus::Error::Failure(error.to_string()))?;
    ready
        .recv()
        .map_err(|_| zbus::Error::Failure("the bus thread stopped".into()))?
}
