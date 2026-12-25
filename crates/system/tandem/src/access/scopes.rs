use std::env;
use std::os::fd::OwnedFd;

use adler_scopes::Scopes as Systemd;
use async_lock::OnceCell;
use i18n::t;

use crate::L10N;
use crate::errors::{Answer, TandemError};

const DESCRIPTION: &str = "Program started with tandem";

/// Starts and stops the scopes programs that tandem run started are moved
/// into, through the user's bus, which a test session's own bus stands in
/// for everywhere else.
#[derive(Default)]
pub(crate) struct Scopes {
    systemd: OnceCell<Systemd>,
}

impl Scopes {
    async fn systemd(&self) -> Answer<&Systemd> {
        self.systemd
            .get_or_try_init(|| async {
                let runtime = env::var("XDG_RUNTIME_DIR")
                    .map_err(|error| TandemError::Failed(error.to_string()))?;
                let bus =
                    zbus::connection::Builder::address(format!("unix:path={runtime}/bus").as_str())
                        .build()
                        .await?;
                Ok(Systemd::on(bus).await?)
            })
            .await
    }

    pub(crate) async fn start(&self, name: &str, program: &OwnedFd) -> Answer<()> {
        match self
            .systemd()
            .await?
            .start(name, DESCRIPTION, program)
            .await?
        {
            true => Ok(()),
            false => Err(TandemError::Failed(t!(
                L10N,
                "tandem-error-launch-failed",
                program = name
            ))),
        }
    }

    pub(crate) async fn stop(&self, name: &str) -> Answer<()> {
        Ok(self.systemd().await?.stop(name).await?)
    }
}
