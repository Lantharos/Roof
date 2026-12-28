use std::fs;
use std::time::Duration;

use rustix::time::{ClockId, clock_gettime};
use serde_json::{Value, json};
use zbus::Connection;

use super::gather::call;

pub(super) const UPDATER: &str = "com.lantharos.Updater1";
pub(super) const UPDATER_PATH: &str = "/com/lantharos/Updater1";
const VERSION_LABEL: &str = "org.opencontainers.image.version";
const STAGED: &str = "/var/lib/updater/staged";

/// What the dialog offers before the updater, which takes seconds to start, has answered. It
/// writes the version it staged to the file, which only lasts until the computer restarts.
pub(super) fn expected() -> Value {
    let uptime = clock_gettime(ClockId::Boottime);
    let uptime = Duration::new(uptime.tv_sec as u64, uptime.tv_nsec as u32);
    let staged = fs::metadata(STAGED)
        .and_then(|file| file.modified())
        .is_ok_and(|at| at.elapsed().is_ok_and(|ago| ago < uptime));
    match fs::read_to_string(STAGED) {
        Ok(version) if staged => {
            json!({ "version": version, "scheduled": false, "prepared": true })
        }
        _ => Value::Null,
    }
}

pub(super) async fn staged(bus: &Connection) -> Option<Value> {
    let (status,): (String,) = call(bus, UPDATER, UPDATER_PATH, UPDATER, "Status", &()).await?;
    let status: Value = serde_json::from_str(&status).ok()?;
    let staged = &status["host"]["status"]["staged"];
    let booted = &status["host"]["status"]["booted"];
    let followed = |deployment: &Value| deployment["image"]["image"]["image"].clone();
    if staged.is_null() || followed(staged) != followed(booted) {
        return Some(Value::Null);
    }
    let digest = staged["image"]["imageDigest"].as_str().unwrap_or_default();
    let label = &status["configs"][digest]["config"]["Labels"][VERSION_LABEL];
    let version = if label.is_string() {
        label.clone()
    } else {
        staged["image"]["version"].clone()
    };
    let download_only = staged["downloadOnly"].as_bool().unwrap_or(false);
    Some(json!({ "version": version, "scheduled": !download_only, "prepared": download_only }))
}
