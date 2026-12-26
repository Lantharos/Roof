use std::collections::HashMap;

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedVariant};

use crate::notices::{Notice, Notices};

const TRUST: &str = "com.lantharos.Trust1";
const TRUST_PATH: &str = "/com/lantharos/Trust1";
const ICON: &str = "drive-harddisk-symbolic";
const MOVING: [&str; 2] = ["moving", "finishing"];

fn stage(changed: &HashMap<String, OwnedVariant>) -> Option<String> {
    let disk = changed.get("Disk")?;
    let disk = HashMap::<String, OwnedVariant>::try_from(disk.try_clone().ok()?).ok()?;
    String::try_from(disk.get("Resize")?.try_clone().ok()?).ok()
}

async fn current(system: &Connection) -> Option<String> {
    let reply = system
        .call_method(
            Some(TRUST),
            TRUST_PATH,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(TRUST, "Disk"),
        )
        .await
        .ok()?;
    let disk: OwnedVariant = reply.body().deserialize().ok()?;
    stage(&HashMap::from([("Disk".to_owned(), disk)]))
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
    let mut previous = current(system).await.unwrap_or_default();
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
