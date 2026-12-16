use std::collections::HashMap;
use std::path::Path;
use std::thread;
use std::time::Duration;

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant};

use crate::notices::{Notice, Notices};

const TRUST: &str = "com.lantharos.Trust1";
const TRUST_PATH: &str = "/com/lantharos/Trust1";
const ICON: &str = "drive-harddisk-symbolic";
const MOVING: [&str; 2] = ["moving", "finishing"];
const ON_TRIAL: &str =
    "/sys/firmware/efi/efivars/LoaderBootCountPath-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";
const SETTLE: Duration = Duration::from_secs(5);

pub(crate) fn confirm_startup(system: Connection) -> std::io::Result<()> {
    if !Path::new(ON_TRIAL).exists() {
        return Ok(());
    }
    thread::Builder::new()
        .name("roof-system-startup".into())
        .spawn(move || {
            thread::sleep(SETTLE);
            let confirmed = zbus::block_on(system.call_method(
                Some(TRUST),
                TRUST_PATH,
                Some(TRUST),
                "ConfirmStartup",
                &(),
            ));
            if let Err(error) = confirmed {
                eprintln!("roof-system: this start of Luft couldn't be confirmed: {error}");
            }
        })?;
    Ok(())
}

fn stage(changed: &HashMap<String, OwnedVariant>) -> Option<String> {
    let disk = changed.get("Disk")?;
    let disk = HashMap::<String, OwnedVariant>::try_from(disk.try_clone().ok()?).ok()?;
    String::try_from(disk.get("Resize")?.try_clone().ok()?).ok()
}

pub(crate) async fn follow(system: &Connection, notices: &Notices) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(TRUST)
        .interface("org.freedesktop.DBus.Properties")
        .member("PropertiesChanged")
        .path(TRUST_PATH)
        .build()?;
    let mut changes = MessageStream::for_match_rule(rule, system, None).await?;
    let mut previous = String::new();
    while let Some(change) = changes.next().await {
        let Ok((_, changed, _)) =
            change?
                .body()
                .deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>()
        else {
            continue;
        };
        let Some(now) = stage(&changed) else {
            continue;
        };
        if MOVING.contains(&previous.as_str()) {
            let told = match now.as_str() {
                "" => Some(("health-luft-moved-title", "health-luft-moved-body")),
                "paused" => Some((
                    "health-luft-move-paused-title",
                    "health-luft-move-paused-body",
                )),
                _ => None,
            };
            if let Some((title, body)) = told {
                notices
                    .show(
                        Notice::new(crate::L10N.t(title), crate::L10N.t(body), ICON),
                        0,
                    )
                    .await;
            }
        }
        previous = now;
    }
    Ok(())
}
