use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use i18n::t;
use serde_json::Value;
use settings::Watcher;

use crate::notices::{Action, Notice, Notices, first_time};

const INCIDENTS: &str = "/var/lib/luft-watchdog/incidents";
const ICON: &str = "video-display-symbolic";
struct Incident {
    id: String,
    time: i64,
}

fn newest(folder: &Path) -> Option<Incident> {
    fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".json"))
        .filter_map(|entry| {
            let found: Value = serde_json::from_slice(&fs::read(entry.path()).ok()?).ok()?;
            Some(Incident {
                id: found["id"].as_str()?.to_owned(),
                time: found["time"].as_i64()?,
            })
        })
        .max_by_key(|incident| incident.time)
}

fn local(time: i64) -> libc::tm {
    let mut parts: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&time, &mut parts) };
    parts
}

fn clock(parts: &libc::tm, twelve_hour: bool) -> String {
    if !twelve_hour {
        return format!("{:02}:{:02}", parts.tm_hour, parts.tm_min);
    }
    let hour = match parts.tm_hour % 12 {
        0 => 12,
        hour => hour,
    };
    let half = if parts.tm_hour < 12 { "AM" } else { "PM" };
    format!("{hour}:{:02} {half}", parts.tm_min)
}

fn body(time: i64, twelve_hour: bool) -> String {
    let happened = local(time);
    let now = local(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs() as i64),
    );
    let at = clock(&happened, twelve_hour);
    let today = (happened.tm_year, happened.tm_yday) == (now.tm_year, now.tm_yday);
    let date = t!(
        crate::L10N,
        "incident-date",
        day = happened.tm_mday,
        month = happened.tm_mon + 1
    );
    t!(
        crate::L10N,
        "health-gpu-reset-body",
        day = if today { "today" } else { "other" },
        date = date,
        time = at
    )
}

pub(crate) async fn notify(notices: &Notices) -> zbus::Result<()> {
    let Some(incident) = newest(Path::new(INCIDENTS)) else {
        return Ok(());
    };
    notices.shell().await?;
    if !first_time("kestrel/last-incident", &incident.id) {
        return Ok(());
    }
    let twelve_hour = Watcher::new().is_ok_and(|watcher| watcher.settings().twelve_hour);
    let mut notice = Notice::new(
        t!(crate::L10N, "health-gpu-reset-title"),
        body(incident.time, twelve_hour),
        ICON,
    );
    notice.buttons.push((
        t!(crate::L10N, "health-gpu-reset-details"),
        Action::OpenSettings("system"),
    ));
    notices.show(notice, 0).await;
    Ok(())
}
