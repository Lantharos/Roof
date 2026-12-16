use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use crate::notices::{Action, Notice, Notices};

const UPDATER: &str = "com.lantharos.Updater1";
const UPDATER_PATH: &str = "/com/lantharos/Updater1";
const ICON: &str = "software-update-available-symbolic";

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
    while let Some(signal) = found.next().await {
        let Ok(ready) = signal?.body().deserialize::<bool>() else {
            continue;
        };
        if shown != 0 {
            notices.withdraw(shown).await;
        }
        let (title, body) = if ready {
            (
                "Updates are ready to install",
                "Restart when it suits you to install them.",
            )
        } else {
            (
                "System updates are available",
                "Open Settings to download and install them.",
            )
        };
        let mut notice = Notice::new(title, body, ICON);
        notice.clicked = Some(Action::OpenSettings("system"));
        shown = notices.show(notice, 0).await;
    }
    Ok(())
}
