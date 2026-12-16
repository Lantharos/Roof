use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use roof_settings::Watcher;
use serde_json::Value;

use crate::notices::{Action, Notice, Notices};

const INCIDENTS: &str = "/var/lib/kestrel-watchdog/incidents";
const ICON: &str = "video-display-symbolic";
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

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

fn last_notified() -> Option<PathBuf> {
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".local/state")))?;
    Some(state.join("kestrel/last-incident"))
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
    if today {
        return format!(
            "Your computer restarted itself today at {at}. Settings shows what can keep it from happening again."
        );
    }
    let date = format!("{} {}", happened.tm_mday, MONTHS[happened.tm_mon as usize]);
    format!(
        "Your computer restarted itself on {date} at {at}. Settings shows what can keep it from happening again."
    )
}

pub(crate) async fn notify(notices: &Notices) {
    let (Some(incident), Some(remembered)) = (newest(Path::new(INCIDENTS)), last_notified()) else {
        return;
    };
    if fs::read_to_string(&remembered).is_ok_and(|told| told.trim() == incident.id) {
        return;
    }
    if let Some(folder) = remembered.parent() {
        let _ = fs::create_dir_all(folder);
    }
    if let Err(error) = fs::write(&remembered, format!("{}\n", incident.id)) {
        eprintln!("roof-system: the incident wasn't remembered: {error}");
    }
    let twelve_hour = Watcher::new().is_ok_and(|watcher| watcher.settings().twelve_hour);
    let mut notice = Notice::new(
        "The graphics driver stopped responding",
        body(incident.time, twelve_hour),
        ICON,
    );
    notice
        .buttons
        .push(("Details".into(), Action::OpenSettings("system")));
    notices.show(notice, 0).await;
}
