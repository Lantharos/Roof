use std::fs;
use std::path::Path;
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

fn download_to(cache: &Path) -> Option<String> {
    let rates = download()?;
    super::store(cache, &rates);
    Some(rates)
}

/// The rates that were downloaded last, and how long ago.
fn kept(cache: &Path) -> Option<(String, Option<Duration>)> {
    let meta = cache.metadata().ok()?;
    if meta.len() > MAX as u64 {
        return None;
    }
    let rates = valid(&fs::read(cache).ok()?)?;
    Some((rates, meta.modified().ok()?.elapsed().ok()))
}

pub(super) async fn watch(out: &Outbox, wanted: Receiver<()>) {
    let cache = glib::user_cache_dir().join("kestrel/currency-rates.json");
    let mut next = Instant::now();
    let path = cache.clone();
    if let Some((saved, age)) = blocking::unblock(move || kept(&path)).await {
        out.send("currency-rates", saved);
        next += age.map_or(Duration::ZERO, |age| FRESH.saturating_sub(age));
    }
    while wanted.recv().await.is_ok() {
        if Instant::now() < next
            || !settings::Snapshot::current().flag("/com/lantharos/luft/online-lookups", true)
        {
            continue;
        }
        let path = cache.clone();
        if let Some(data) = blocking::unblock(move || download_to(&path)).await {
            out.send("currency-rates", data);
            next = Instant::now() + FRESH;
        } else {
            next = Instant::now() + HOUR;
        }
    }
}
