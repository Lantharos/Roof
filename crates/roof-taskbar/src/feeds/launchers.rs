use std::collections::{HashMap, HashSet};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::thread;

use adler::{Feed, Update};
use futures_lite::{StreamExt, stream};
use roof_status::Notifier;
use serde_json::{Map, Value, json};
use zbus::OwnedVariant;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, MessageStream};

const ENTRY: &str = "com.canonical.Unity.LauncherEntry";
const BUS: &str = "org.freedesktop.DBus";
const MOST_APPS_PER_SENDER: usize = 16;
const LONGEST_APP_ID: usize = 255;

#[derive(Clone, Copy, Default)]
struct Entry {
    count: i64,
    count_visible: bool,
    progress: f64,
    progress_visible: bool,
    urgent: bool,
}

impl Entry {
    fn apply(&mut self, name: &str, value: &OwnedVariant) {
        match name {
            "count" => self.count = i64::try_from(value).unwrap_or(self.count),
            "count-visible" => {
                self.count_visible = bool::try_from(value).unwrap_or(self.count_visible)
            }
            "progress" => self.progress = f64::try_from(value).unwrap_or(self.progress),
            "progress-visible" => {
                self.progress_visible = bool::try_from(value).unwrap_or(self.progress_visible)
            }
            "urgent" => self.urgent = bool::try_from(value).unwrap_or(self.urgent),
            _ => {}
        }
    }

    fn json(self) -> Value {
        json!({
            "count": self.count,
            "countVisible": self.count_visible,
            "progress": self.progress,
            "progressVisible": self.progress_visible,
            "urgent": self.urgent,
        })
    }
}

#[derive(Default)]
struct Entries {
    apps: HashMap<String, Entry>,
    senders: HashMap<String, HashSet<String>>,
}

impl Entries {
    fn update(
        &mut self,
        sender: &str,
        app: &str,
        properties: &HashMap<String, OwnedVariant>,
    ) -> bool {
        let apps = self.senders.entry(sender.to_owned()).or_default();
        if app.len() > LONGEST_APP_ID || (!apps.contains(app) && apps.len() >= MOST_APPS_PER_SENDER)
        {
            return false;
        }
        apps.insert(app.to_owned());
        let entry = self.apps.entry(app.to_owned()).or_default();
        for (name, value) in properties {
            entry.apply(name, value);
        }
        true
    }

    fn forget(&mut self, sender: &str) -> bool {
        let Some(apps) = self.senders.remove(sender) else {
            return false;
        };
        for app in apps {
            self.apps.remove(&app);
        }
        true
    }

    fn json(&self) -> String {
        let entries: Map<String, Value> = self
            .apps
            .iter()
            .map(|(app, entry)| (app.clone(), entry.json()))
            .collect();
        Value::Object(entries).to_string()
    }
}

pub(crate) struct Launchers {
    notifier: Notifier,
    woken: OwnedFd,
}

impl Launchers {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let publisher = notifier.clone();
        thread::Builder::new()
            .name("roof-launchers".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow(publisher)) {
                    eprintln!("roof: app badges stopped: {error}");
                }
            })?;
        Ok(Self { notifier, woken })
    }
}

impl Feed for Launchers {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }
}

async fn follow(notifier: Notifier) -> zbus::Result<()> {
    let connection = Connection::session().await?;
    let updates = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(ENTRY)
        .member("Update")
        .build()?;
    let owners = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .member("NameOwnerChanged")
        .build()?;
    let mut messages = stream::or(
        MessageStream::for_match_rule(updates, &connection, None).await?,
        MessageStream::for_match_rule(owners, &connection, None).await?,
    );
    let mut entries = Entries::default();
    notifier.publish("launchers", entries.json());
    while let Some(message) = messages.next().await {
        if changed(&mut entries, &message?) {
            notifier.publish("launchers", entries.json());
        }
    }
    Ok(())
}

fn changed(entries: &mut Entries, message: &Message) -> bool {
    let header = message.header();
    if header
        .member()
        .is_some_and(|member| member == "NameOwnerChanged")
    {
        return message
            .body()
            .deserialize::<(String, String, String)>()
            .is_ok_and(|(name, _, owner)| owner.is_empty() && entries.forget(&name));
    }
    let Some(sender) = header.sender().map(|sender| sender.to_string()) else {
        return false;
    };
    let Ok((uri, properties)) = message
        .body()
        .deserialize::<(String, HashMap<String, OwnedVariant>)>()
    else {
        return false;
    };
    let app = uri.strip_prefix("application://").unwrap_or(&uri);
    entries.update(
        &sender,
        app.strip_suffix(".desktop").unwrap_or(app),
        &properties,
    )
}
