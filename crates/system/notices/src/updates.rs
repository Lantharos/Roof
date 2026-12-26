use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use crate::notices::{Action, Notice, Notices, first_time};

const UPDATER: &str = "com.lantharos.Updater1";
const UPDATER_PATH: &str = "/com/lantharos/Updater1";
const ICON: &str = "software-update-available-symbolic";
const STAGED: &str = "/var/lib/updater/staged";
const FOUND: &str = "/var/lib/updater/found";
const ANNOUNCED: &str = "roof/announced-update";

fn written(file: &str) -> Option<SystemTime> {
    fs::metadata(file).and_then(|file| file.modified()).ok()
}

/// Whether this is the first notice about an update the updater noted at this time.
fn untold(noted: SystemTime) -> bool {
    noted
        .duration_since(UNIX_EPOCH)
        .is_ok_and(|at| first_time(ANNOUNCED, &at.as_nanos().to_string()))
}

/// When the version waiting for a restart was downloaded. The updater's file outlives the
/// restart that installs it, so only one written since then counts.
fn staged() -> Option<SystemTime> {
    let written = written(STAGED)?;
    let uptime = fs::read_to_string("/proc/uptime").ok()?;
    let uptime = Duration::from_secs_f64(uptime.split_whitespace().next()?.parse().ok()?);
    written
        .elapsed()
        .is_ok_and(|ago| ago < uptime)
        .then_some(written)
}

async fn announce(notices: &Notices, shown: u32, ready: bool) -> u32 {
    if shown != 0 {
        notices.withdraw(shown).await;
    }
    let (title, body) = if ready {
        ("updates-ready-title", "updates-ready-body")
    } else {
        ("updates-available-title", "updates-available-body")
    };
    let mut notice = Notice::new(crate::L10N.t(title), crate::L10N.t(body), ICON);
    notice.clicked = Some(Action::OpenSettings("system"));
    notices.show(notice, 0).await
}

pub(crate) async fn follow(system: &Connection, notices: &Notices) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(UPDATER)
        .interface(UPDATER)
        .member("UpdateFound")
        .path(UPDATER_PATH)
        .build()?;
    let mut found = MessageStream::for_match_rule(rule, system, None).await?;
    let mut shown = 0;
    let waiting = staged()
        .map(|staged| (staged, true))
        .or_else(|| Some((written(FOUND)?, false)));
    if let Some((noted, ready)) = waiting {
        notices.shell().await?;
        if untold(noted) {
            shown = announce(notices, shown, ready).await;
        }
    }
    while let Some(signal) = found.next().await {
        let Ok(ready) = signal?.body().deserialize::<bool>() else {
            continue;
        };
        if let Some(noted) = written(if ready { STAGED } else { FOUND }) {
            untold(noted);
        }
        shown = announce(notices, shown, ready).await;
    }
    Ok(())
}
