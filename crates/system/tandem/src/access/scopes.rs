use std::env;
use std::os::fd::{AsFd, OwnedFd};

use async_lock::OnceCell;
use futures_lite::StreamExt;
use i18n::t;
use zbus::message::Type;
use zbus::{Connection, Fd, MatchRule, MessageStream, OwnedObjectPath, Variant as Value};

use crate::L10N;
use crate::errors::{Answer, TandemError};

const SYSTEMD: &str = "org.freedesktop.systemd1";
const PATH: &str = "/org/freedesktop/systemd1";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const DESCRIPTION: &str = "Program started with tandem";

type Properties<'a> = Vec<(&'a str, Value<'a>)>;

/// Starts and stops the scopes programs that tandem run started are moved
/// into, through the user's bus, which a test session's own bus stands in
/// for everywhere else.
#[derive(Default)]
pub(crate) struct Scopes {
    systemd: OnceCell<Connection>,
}

impl Scopes {
    async fn connection(&self) -> Answer<&Connection> {
        self.systemd
            .get_or_try_init(|| async {
                let runtime = env::var("XDG_RUNTIME_DIR")
                    .map_err(|error| TandemError::Failed(error.to_string()))?;
                let systemd =
                    zbus::connection::Builder::address(format!("unix:path={runtime}/bus").as_str())
                        .build()
                        .await?;
                systemd
                    .call_method(Some(SYSTEMD), PATH, Some(MANAGER), "Subscribe", &())
                    .await?;
                Ok(systemd)
            })
            .await
    }

    pub(crate) async fn start(&self, name: &str, program: &OwnedFd) -> Answer<()> {
        let systemd = self.connection().await?;
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SYSTEMD)
            .interface(MANAGER)
            .member("JobRemoved")
            .build()?;
        let mut removed = MessageStream::for_match_rule(rule, systemd, None).await?;
        let properties: Properties<'_> = vec![
            ("PIDFDs", Value::from(vec![Fd::from(program.as_fd())])),
            ("CollectMode", Value::from("inactive-or-failed")),
            ("Description", Value::from(DESCRIPTION)),
        ];
        let auxiliary: Vec<(&str, Properties<'_>)> = Vec::new();
        systemd
            .call_method(
                Some(SYSTEMD),
                PATH,
                Some(MANAGER),
                "StartTransientUnit",
                &(name, "fail", properties, auxiliary),
            )
            .await?;
        while let Some(message) = removed.next().await {
            let (_, _, unit, result): (u32, OwnedObjectPath, String, String) =
                message?.body().deserialize()?;
            if unit == name {
                return match result.as_str() {
                    "done" => Ok(()),
                    _ => Err(TandemError::Failed(t!(
                        L10N,
                        "tandem-error-launch-failed",
                        program = name
                    ))),
                };
            }
        }
        Err(TandemError::Failed(t!(
            L10N,
            "tandem-error-launch-failed",
            program = name
        )))
    }

    pub(crate) async fn stop(&self, name: &str) -> Answer<()> {
        self.connection()
            .await?
            .call_method(
                Some(SYSTEMD),
                PATH,
                Some(MANAGER),
                "StopUnit",
                &(name, "replace"),
            )
            .await?;
        Ok(())
    }
}
