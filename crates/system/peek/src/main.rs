mod access;
mod control;
mod errors;
mod host;
mod policy;
mod service;
mod tasks;

use std::error::Error;

use futures_lite::future;
use i18n::{Localizer, localizer};

use access::WindowAccess;
use control::{Desk, Windows};
use host::Hidden;
use policy::Policy;
use service::{PATH, Service};

static L10N: Localizer = localizer!("../../../locales", ["peek", "capture"]);

const NAME: &str = "com.lantharos.Roof.Peek";

fn main() -> Result<(), Box<dyn Error>> {
    i18n::translate(&L10N);
    let hidden = Hidden::asked().transpose()?;
    let windows = Windows::new(Desk::start()?);
    zbus::block_on(tasks::run(async {
        let (policy, ready) = match hidden {
            Some(Hidden { policy, ready }) => (policy, Some(ready)),
            None => (
                Policy::Desktop {
                    access: WindowAccess::new(),
                },
                None,
            ),
        };
        let access = match &policy {
            Policy::Desktop { access } => Some(access.clone()),
            Policy::Hidden { .. } => None,
        };
        let connection = zbus::connection::Builder::session()
            .serve_at(PATH, Service::new(policy, windows))
            .name(NAME)
            .build()
            .await?;
        if let Some(ready) = ready {
            Hidden::announce(ready)?;
        }
        if let Some(access) = access {
            access::follow_revoked(connection.clone(), access).await?;
        }
        future::pending::<Result<(), Box<dyn Error>>>().await
    }))
}
