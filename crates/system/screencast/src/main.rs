mod failure;
mod files;
mod recorder;
mod service;

use std::env;
use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use luft_dbus::idle::Idle;
use luft_dbus::runtime;
use zbus::connection::Builder;

use service::{PATH, Service};

const NAME: &str = "com.lantharos.Roof.Screencast";
const EXIT_WHEN_IDLE_FOR: Duration = Duration::from_secs(30);

fn main() -> Result<(), Box<dyn Error>> {
    luft_dbus::panics::report();
    let shell = env::current_exe()?
        .parent()
        .expect("an executable lives in a folder")
        .join("shell");
    let idle = Arc::new(Idle::default());
    runtime::block_on(async {
        let connection = Builder::session()
            .serve_at(PATH, Service::new(shell, idle.clone()))
            .name(NAME)
            .build()
            .await?;
        idle.wait(EXIT_WHEN_IDLE_FOR).await;
        connection.release_name(NAME).await?;
        Ok(())
    })
}
