use std::sync::atomic::{AtomicU64, Ordering};

use zbus::Connection;

use super::Level;
use crate::errors::Answer;

const ROOF: &str = "com.lantharos.Roof";
const PATH: &str = "/com/lantharos/Roof/Dialogs";
const DIALOGS: &str = "com.lantharos.Roof.Dialogs";

static ASKED: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Reply {
    Deny,
    Always(String),
    UntilQuit,
}

/// Asks the person whether a program may see or use their windows.
pub(crate) async fn ask(
    connection: &Connection,
    level: Level,
    app: &str,
    revision: &str,
    window: &str,
) -> Answer<Reply> {
    let request = format!("tandem-{}", ASKED.fetch_add(1, Ordering::Relaxed));
    let (answer, grant): (String, String) = connection
        .call_method(
            Some(ROOF),
            PATH,
            Some(DIALOGS),
            "AllowTandem",
            &(request, level.name(), (app, revision), window),
        )
        .await?
        .body()
        .deserialize()?;
    Ok(match answer.as_str() {
        "always" if !grant.is_empty() => Reply::Always(grant),
        "until-quit" => Reply::UntilQuit,
        _ => Reply::Deny,
    })
}
