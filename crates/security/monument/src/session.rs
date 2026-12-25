use std::env;
use std::os::fd::BorrowedFd;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;

use adler::{Feed, Update};
use futures_lite::StreamExt;
use serde_json::json;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath};

use settings::Watcher;

use feeds::outbox::{self, Inbox, Outbox};

const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";
const DARK: &str = "ROOF_LOCK_DARK";

pub(crate) struct Session {
    edit: Arc<AtomicBool>,
    requests: Outbox,
    inbox: Inbox,
}

impl Session {
    pub(crate) fn start(edit: Arc<AtomicBool>) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let requests = outbox.clone();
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
            .name("monument-session".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow(&outbox)) {
                    eprintln!("monument: the login session can't be followed: {error}");
                }
            })?;
        Ok(Self {
            inbox,
            edit,
            requests,
        })
    }
}

impl Feed for Session {
    fn receive(&mut self, topic: &str, _: &str) -> bool {
        match topic {
            "edit-after-unlock" => self.edit.store(true, Ordering::Relaxed),
            "lock-weather" => {
                let outbox = self.requests.clone();
                thread::spawn(move || {
                    let report = zbus::block_on(async {
                        Connection::session()
                            .await?
                            .call_method(
                                Some("com.lantharos.Roof.Extensions"),
                                "/com/lantharos/Roof/Extensions",
                                Some("com.lantharos.Roof.Extensions"),
                                "LockWeather",
                                &(),
                            )
                            .await?
                            .body()
                            .deserialize::<String>()
                    });
                    if let Ok(report) = report {
                        outbox.send("weather", report);
                    }
                });
            }
            _ => return false,
        }
        true
    }

    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }
}

async fn follow(outbox: &Outbox) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let (woke, unlocked) =
        futures_lite::future::zip(follow_wakes(&bus, outbox), follow_unlock(outbox, &bus)).await;
    woke.and(unlocked)
}

pub(crate) async fn follow_wakes(bus: &Connection, outbox: &Outbox) -> zbus::Result<()> {
    let resumes = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .interface(MANAGER)
        .member("PrepareForSleep")
        .build()?;
    let mut resumes = MessageStream::for_match_rule(resumes, bus, None).await?;
    let mut wakes = 0u32;
    while let Some(message) = resumes.next().await {
        if matches!(message?.body().deserialize::<bool>(), Ok(false)) {
            wakes += 1;
            outbox.send("wake", wakes.to_string());
        }
    }
    Ok(())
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

pub(crate) fn unlocked(edit: bool) {
    let cleared = zbus::block_on(async {
        let bus = Connection::system().await?;
        if let Some(path) = own_session(&bus).await? {
            set_locked_hint(&bus, &path, false).await?;
        }
        zbus::Result::Ok(())
    });
    if let Err(error) = cleared {
        eprintln!("monument: logind still thinks the session is locked: {error}");
    }
    if edit
        && let Err(error) = std::process::Command::new("gio")
            .args(["open", "luft-settings:appearance/lock"])
            .spawn()
    {
        eprintln!("monument: couldn't open lock screen settings: {error}");
    }
}
