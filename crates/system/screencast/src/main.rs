mod failure;
mod files;
mod recorder;
mod service;

use std::env;
use std::error::Error;

use service::{PATH, Service};

const NAME: &str = "com.lantharos.Roof.Screencast";

fn main() -> Result<(), Box<dyn Error>> {
    luft_dbus::panics::report();
    let supported = recorder::pipelines::supported();
    let shell = env::current_exe()?
        .parent()
        .expect("an executable lives in a folder")
        .join("shell");
    zbus::block_on(async {
        let connection = zbus::connection::Builder::session()
            .serve_at(PATH, Service::new(shell, supported))
            .name(NAME)
            .build()
            .await?;
        connection.closed().await;
        Ok(())
    })
}
