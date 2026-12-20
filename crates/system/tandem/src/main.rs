mod access;
mod control;
mod errors;
mod host;
mod inspect;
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

static L10N: Localizer = localizer!("../../../locales", ["tandem", "capture"]);

const NAME: &str = "com.lantharos.Roof.Tandem";

fn main() -> Result<(), Box<dyn Error>> {
    i18n::translate(&L10N);
    let hidden = Hidden::asked().transpose()?;
    let desk = Desk::start()?;
    let windows = Windows::new(desk.clone());
    zbus::block_on(tasks::run(async {
        let (policy, ready) = match hidden {
            Some(Hidden { policy, ready }) => {
                desk.observe(1);
                (policy, Some(ready))
            }
            None => (
                Policy::Desktop {
                    access: WindowAccess::new(desk)?,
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
            return Err(i18n::t!(L10N, "tandem-disconnected").into());
        }
        future::pending::<Result<(), Box<dyn Error>>>().await
    }))
}
