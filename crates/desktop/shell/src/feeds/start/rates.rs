use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

use async_channel::Receiver;
use feeds::outbox::Outbox;
use serde_json::Value;

const HOUR: Duration = Duration::from_secs(3600);
const FRESH: Duration = Duration::from_secs(12 * 3600);
const MAX: usize = 65536;

fn valid(data: &[u8]) -> Option<String> {
    let contents = std::str::from_utf8(data).ok()?;
    let rates: Value = serde_json::from_str(contents).ok()?;
    rates["eur"]
        .as_object()?
        .iter()
        .any(|(code, value)| {
            code.len() == 3
                && code.bytes().all(|c| c.is_ascii_lowercase())
                && value.as_f64().is_some_and(|n| (1e-6..=1e9).contains(&n))
        })
        .then(|| contents.to_owned())
}

fn download() -> Option<String> {
    let output = Command::new("curl")
        .args([
            "--disable",
            "--silent",
            "--fail",
            "--connect-timeout",
            "10",
            "--max-time",
            "20",
            "--max-filesize",
        ])
        .arg(MAX.to_string())
        .args(["--user-agent", "Luft", "https://luft.computer/api/rates"])
        .output()
        .ok()?;
    if !output.status.success() || output.stdout.len() > MAX {
        return None;
    }
    valid(&output.stdout)
}

pub(super) async fn watch(out: &Outbox, wanted: Receiver<()>) {
    let cache = glib::user_cache_dir().join("kestrel/currency-rates.json");
    let mut next = Instant::now();
    if let Ok(meta) = cache.metadata()
        && meta.len() <= MAX as u64
        && let Some(saved) = fs::read(&cache).ok().and_then(|data| valid(&data))
    {
        out.send("currency-rates", saved);
        if let Some(age) = meta.modified().ok().and_then(|time| time.elapsed().ok()) {
            next += FRESH.saturating_sub(age);
        }
    }
    while wanted.recv().await.is_ok() {
        if Instant::now() < next
            || !settings::Snapshot::current().flag("/com/lantharos/kestrel/online-lookups", true)
        {
            continue;
        }
        if let Some(data) = blocking::unblock(download).await {
            super::store(&cache, &data);
            out.send("currency-rates", data);
            next = Instant::now() + FRESH;
        } else {
            next = Instant::now() + HOUR;
        }
    }
}
