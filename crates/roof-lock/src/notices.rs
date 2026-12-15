use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use futures_lite::StreamExt;
use roof_settings::Watcher;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use roof_status::outbox::{self, Inbox, Outbox};

const TASKBAR: &str = "org.freedesktop.Notifications";
const PATH: &str = "/com/lantharos/Roof/LockScreen";
const INTERFACE: &str = "com.lantharos.Roof.LockScreen";
const PREVIEWS: usize = 3;
const CRITICAL: u64 = 2;

pub(crate) struct Notices {
    inbox: Inbox,
}

impl Notices {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let policy = Watcher::new()?;
        thread::Builder::new()
            .name("roof-lock-notices".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow(&outbox, &policy)) {
                    eprintln!("roof-lock: notifications can't be shown: {error}");
                }
            })?;
        Ok(Self { inbox })
    }
}

impl Feed for Notices {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "media" {
            return false;
        }
        let Some(action) = serde_json::from_str::<Value>(json)
            .ok()
            .and_then(|action| action.as_str().map(str::to_owned))
        else {
            return false;
        };
        thread::spawn(move || {
            let asked = zbus::block_on(async {
                Connection::session()
                    .await?
                    .call_method(Some(TASKBAR), PATH, Some(INTERFACE), "Control", &(action,))
                    .await
            });
            if let Err(error) = asked {
                eprintln!("roof-lock: the player didn't answer: {error}");
            }
        });
        true
    }
}

async fn follow(outbox: &Outbox, policy: &Watcher) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(TASKBAR)
        .path(PATH)
        .interface(INTERFACE)
        .member("Changed")
        .build()?;
    let mut changes = MessageStream::for_match_rule(rule, &bus, None).await?;
    loop {
        let reply = bus
            .call_method(Some(TASKBAR), PATH, Some(INTERFACE), "Summary", &())
            .await?;
        let (notices, media): (String, String) = reply.body().deserialize()?;
        let notices: Vec<Value> = serde_json::from_str(&notices).unwrap_or_default();
        outbox.send("notices", grouped(&notices, policy).to_string());
        outbox.send("media", media);
        if changes.next().await.is_none() {
            return Ok(());
        }
    }
}

fn grouped(notices: &[Value], policy: &Watcher) -> Value {
    let mut apps: Vec<(&str, Vec<&Value>)> = Vec::new();
    for notice in notices {
        let app = notice["app"].as_str().unwrap_or_default();
        match apps.iter_mut().find(|(known, _)| *known == app) {
            Some((_, group)) => group.push(notice),
            None => apps.push((app, vec![notice])),
        }
    }
    let groups: Vec<Value> = apps
        .into_iter()
        .filter_map(|(app, group)| {
            let shown = policy.lock_screen_notice(app);
            shown.shown.then(|| {
                let previews: Vec<Value> = group
                    .iter()
                    .take(if shown.detailed { PREVIEWS } else { 0 })
                    .map(|notice| json!({ "title": notice["title"], "body": notice["body"] }))
                    .collect();
                json!({
                    "app": app,
                    "title": group[0]["name"],
                    "icon": group[0]["icon"],
                    "count": group.len(),
                    "critical": group.iter().any(|notice| notice["urgency"].as_u64() == Some(CRITICAL)),
                    "previews": previews,
                })
            })
        })
        .collect();
    Value::Array(groups)
}
