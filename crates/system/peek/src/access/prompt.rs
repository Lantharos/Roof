use std::sync::atomic::{AtomicU64, Ordering};

use zbus::Connection;

use super::Level;
use crate::errors::Answer;

const ROOF: &str = "com.lantharos.Roof";
const PATH: &str = "/com/lantharos/Roof/Dialogs";
const DIALOGS: &str = "com.lantharos.Roof.Dialogs";

static ASKED: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reply {
    Deny,
    Once,
    UntilQuit,
}

/// Asks the person whether a program may see or use their windows.
pub(crate) async fn ask(connection: &Connection, level: Level) -> Answer<Reply> {
    let request = format!("peek-{}", ASKED.fetch_add(1, Ordering::Relaxed));
    let answer: String = connection
        .call_method(
            Some(ROOF),
            PATH,
            Some(DIALOGS),
            "AllowPeek",
            &(request, level.name()),
        )
        .await?
        .body()
        .deserialize()?;
    Ok(match answer.as_str() {
        "once" => Reply::Once,
        "until-quit" => Reply::UntilQuit,
        _ => Reply::Deny,
    })
}
