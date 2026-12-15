use std::env;
use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use futures_lite::StreamExt;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath};

use roof_settings::Watcher;

use roof_status::outbox::{self, Inbox, Outbox};

const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";
const DARK: &str = "ROOF_LOCK_DARK";

#[derive(Clone, Copy)]
enum Power {
    Suspend,
    Restart,
    ShutDown,
}

impl Power {
    fn method(self) -> &'static str {
        match self {
            Self::Suspend => "Suspend",
            Self::Restart => "Reboot",
            Self::ShutDown => "PowerOff",
        }
    }
}

pub(crate) struct Session {
    inbox: Inbox,
}

impl Session {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let idle = Watcher::new()?.locking().idle;
        outbox.send(
            "shade",
            json!({
                "dark": env::var_os(DARK).is_some(),
                "idle": idle.map(|idle| idle.as_millis() as u64),
            })
            .to_string(),
        );
        thread::Builder::new()
            .name("roof-lock-session".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow(&outbox)) {
                    eprintln!("roof-lock: the login session can't be followed: {error}");
                }
            })?;
        Ok(Self { inbox })
    }
}

impl Feed for Session {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "power" {
            return false;
        }
        let power = match serde_json::from_str::<Value>(json)
            .ok()
            .as_ref()
            .and_then(Value::as_str)
        {
            Some("suspend") => Power::Suspend,
            Some("restart") => Power::Restart,
            Some("power-off") => Power::ShutDown,
            _ => return false,
        };
        thread::spawn(move || {
            let asked = zbus::block_on(async {
                Connection::system()
                    .await?
                    .call_method(
                        Some(LOGIN),
                        LOGIN_PATH,
                        Some(MANAGER),
                        power.method(),
                        &(true,),
                    )
                    .await
            });
            if let Err(error) = asked {
                eprintln!("roof-lock: {} didn't go through: {error}", power.method());
            }
        });
        false
    }
}

async fn follow(outbox: &Outbox) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let resumes = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .interface(MANAGER)
        .member("PrepareForSleep")
        .build()?;
    let mut resumes = MessageStream::for_match_rule(resumes, &bus, None).await?;
    let woken = outbox.clone();
    let wakes = async move {
        while let Some(message) = resumes.next().await {
            if matches!(message?.body().deserialize::<bool>(), Ok(false)) {
                woken.send("wake", "true".into());
            }
        }
        zbus::Result::Ok(())
    };
    let (woke, unlocked) = futures_lite::future::zip(wakes, follow_unlock(outbox, &bus)).await;
    woke.and(unlocked)
}

async fn follow_unlock(outbox: &Outbox, bus: &Connection) -> zbus::Result<()> {
    let Some(session) = own_session(bus).await? else {
        return Ok(());
    };
    set_locked_hint(bus, &session, true).await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .interface(SESSION)
        .member("Unlock")
        .path(session.as_ref())
        .build()?;
    let mut unlocks = MessageStream::for_match_rule(rule, bus, None).await?;
    if unlocks.next().await.is_some() {
        outbox.send("session", json!({ "unlocked": true }).to_string());
    }
    Ok(())
}

async fn own_session(bus: &Connection) -> zbus::Result<Option<OwnedObjectPath>> {
    let Ok(id) = env::var("XDG_SESSION_ID") else {
        return Ok(None);
    };
    let reply = bus
        .call_method(Some(LOGIN), LOGIN_PATH, Some(MANAGER), "GetSession", &(id,))
        .await?;
    Ok(Some(reply.body().deserialize()?))
}

async fn set_locked_hint(
    bus: &Connection,
    session: &OwnedObjectPath,
    locked: bool,
) -> zbus::Result<()> {
    bus.call_method(
        Some(LOGIN),
        session,
        Some(SESSION),
        "SetLockedHint",
        &(locked,),
    )
    .await?;
    Ok(())
}

pub(crate) fn unlocked() {
    let cleared = zbus::block_on(async {
        let bus = Connection::system().await?;
        if let Some(path) = own_session(&bus).await? {
            set_locked_hint(&bus, &path, false).await?;
        }
        zbus::Result::Ok(())
    });
    if let Err(error) = cleared {
        eprintln!("roof-lock: logind still thinks the session is locked: {error}");
    }
}
