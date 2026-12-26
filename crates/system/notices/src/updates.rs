use std::fs;
use std::time::{Duration, UNIX_EPOCH};

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use crate::notices::{Action, Notice, Notices, first_time};

const UPDATER: &str = "com.lantharos.Updater1";
const UPDATER_PATH: &str = "/com/lantharos/Updater1";
const ICON: &str = "software-update-available-symbolic";
const STAGED: &str = "/var/lib/updater/staged";
const ANNOUNCED: &str = "roof/announced-update";

/// When the version waiting for a restart was downloaded. The updater's file outlives the
/// restart that installs it, so only one written since then counts.
fn staged() -> Option<String> {
    let written = fs::metadata(STAGED).and_then(|file| file.modified()).ok()?;
    let uptime = fs::read_to_string("/proc/uptime").ok()?;
    let uptime = Duration::from_secs_f64(uptime.split_whitespace().next()?.parse().ok()?);
    let since_boot = written.elapsed().is_ok_and(|ago| ago < uptime);
    let at = written.duration_since(UNIX_EPOCH).ok()?;
    since_boot.then(|| at.as_nanos().to_string())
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
    if staged().is_some_and(|staged| first_time(ANNOUNCED, &staged)) {
        shown = announce(notices, shown, true).await;
    }
    while let Some(signal) = found.next().await {
        let Ok(ready) = signal?.body().deserialize::<bool>() else {
            continue;
        };
        if ready && let Some(staged) = staged() {
            first_time(ANNOUNCED, &staged);
        }
        shown = announce(notices, shown, ready).await;
    }
    Ok(())
}
