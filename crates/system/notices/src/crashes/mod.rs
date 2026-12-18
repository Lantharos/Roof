mod programs;

use std::collections::HashSet;
use std::path::PathBuf;

use futures_lite::StreamExt;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, fdo};

const REPORTS: &str = "com.lantharos.CrashReports1";
const REPORTS_PATH: &str = "/com/lantharos/CrashReports1";
const SCREENSAVER: &str = "org.gnome.ScreenSaver";
const SCREENSAVER_PATH: &str = "/org/gnome/ScreenSaver";

struct Waiting {
    id: String,
    program: String,
    body: String,
}

struct Answer {
    send: bool,
    remember: bool,
}

pub(crate) struct CrashReports {
    bus: Connection,
    prompt: PathBuf,
    answered: HashSet<String>,
}

impl CrashReports {
    pub(crate) fn new(bus: Connection, prompt: PathBuf) -> Self {
        Self {
            bus,
            prompt,
            answered: HashSet::new(),
        }
    }

    pub(crate) async fn follow(mut self) -> zbus::Result<()> {
        let changes = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(REPORTS)
            .interface("org.freedesktop.DBus.Properties")
            .member("PropertiesChanged")
            .path(REPORTS_PATH)
            .build()?;
        let owners = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.DBus")
            .interface("org.freedesktop.DBus")
            .member("NameOwnerChanged")
            .arg(0, REPORTS)
            .build()?;
        let unlocks = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SCREENSAVER)
            .interface(SCREENSAVER)
            .member("ActiveChanged")
            .path(SCREENSAVER_PATH)
            .build()?;
        let mut events = MessageStream::for_match_rule(changes, &self.bus, None)
            .await?
            .or(MessageStream::for_match_rule(owners, &self.bus, None).await?)
            .or(MessageStream::for_match_rule(unlocks, &self.bus, None).await?);
        loop {
            if let Some(waiting) = self.waiting().await {
                self.ask(waiting).await;
                continue;
            }
            if events.next().await.transpose()?.is_none() {
                return Ok(());
            }
        }
    }

    async fn property(&self, name: &str) -> Option<zbus::OwnedVariant> {
        let reply = self
            .bus
            .call_method(
                Some(REPORTS),
                REPORTS_PATH,
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(REPORTS, name),
            )
            .await
            .ok()?;
        reply.body().deserialize().ok()
    }

    async fn available(&self) -> bool {
        self.property("Available")
            .await
            .and_then(|value| bool::try_from(value).ok())
            .unwrap_or(false)
    }

    async fn locked(&self) -> bool {
        let reply = self
            .bus
            .call_method(
                Some(SCREENSAVER),
                SCREENSAVER_PATH,
                Some(SCREENSAVER),
                "GetActive",
                &(),
            )
            .await;
        reply.is_ok_and(|reply| reply.body().deserialize::<bool>().unwrap_or(false))
    }

    async fn waiting(&self) -> Option<Waiting> {
        let running = fdo::DBusProxy::new(&self.bus)
            .await
            .ok()?
            .name_has_owner(REPORTS.try_into().ok()?)
            .await
            .ok()?;
        if !running || !self.available().await || self.locked().await {
            return None;
        }
        let waiting = String::try_from(self.property("Waiting").await?).ok()?;
        let parsed: Value = serde_json::from_str(&waiting).ok()?;
        let waiting = Waiting {
            id: parsed["id"].as_str()?.to_owned(),
            program: parsed["program"].as_str()?.to_owned(),
            body: parsed["body"].as_str()?.to_owned(),
        };
        (!self.answered.contains(&waiting.id)).then_some(waiting)
    }

    async fn ask(&mut self, waiting: Waiting) {
        self.answered.insert(waiting.id.clone());
        let shown = json!({
            "kind": "crash",
            "title": programs::closed_title(&waiting.program),
            "body": waiting.body,
        });
        let Some(answer) = self.prompted(&shown).await else {
            return;
        };
        let answered = self
            .bus
            .call_method(
                Some(REPORTS),
                REPORTS_PATH,
                Some(REPORTS),
                "Answer",
                &(waiting.id.as_str(), answer.send, answer.remember),
            )
            .await;
        if let Err(error) = answered {
            eprintln!("notices: couldn't answer about a crash report: {error}");
        }
    }

    async fn prompted(&self, shown: &Value) -> Option<Answer> {
        use futures_lite::io::AsyncWriteExt;
        let mut child = match async_process::Command::new(&self.prompt)
            .arg("dialog")
            .stdin(async_process::Stdio::piped())
            .stdout(async_process::Stdio::piped())
            .kill_on_drop(true)
            .spawn()
        {
            Ok(child) => child,
            Err(error) => {
                eprintln!("notices: the crash report question couldn't be asked: {error}");
                return None;
            }
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(format!("{shown}\n").as_bytes()).await;
        }
        let said: Value = match child.output().await {
            Ok(output) => serde_json::from_slice(&output.stdout).ok()?,
            Err(error) => {
                eprintln!("notices: the crash report question couldn't be asked: {error}");
                return None;
            }
        };
        Some(Answer {
            send: said["send"].as_bool()?,
            remember: said["remember"].as_bool()?,
        })
    }
}
