use std::env;
use std::os::fd::OwnedFd;
use std::thread;

use futures_lite::{StreamExt, stream};
use i18n::t;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath};

use crate::requests::{Request, Requests};

const LOGIN: &str = "org.freedesktop.login1";
const LOGIN_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";

pub(crate) fn follow(requests: Requests) -> std::io::Result<()> {
    let Ok(id) = env::var("XDG_SESSION_ID") else {
        return Ok(());
    };
    thread::Builder::new()
        .name("guard-login".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(watch(&id, &requests)) {
                eprintln!("guard: the login session can't be followed: {error}");
            }
        })?;
    Ok(())
}

async fn watch(id: &str, requests: &Requests) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let session: OwnedObjectPath = bus
        .call_method(Some(LOGIN), LOGIN_PATH, Some(MANAGER), "GetSession", &(id,))
        .await?
        .body()
        .deserialize()?;
    let locks = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .interface(SESSION)
        .member("Lock")
        .path(session.as_ref())
        .build()?;
    let sleeps = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .interface(MANAGER)
        .member("PrepareForSleep")
        .build()?;
    let mut signals = stream::or(
        MessageStream::for_match_rule(locks, &bus, None).await?,
        MessageStream::for_match_rule(sleeps, &bus, None).await?,
    );
    let mut inhibitor = Some(inhibit(&bus).await?);
    while let Some(signal) = signals.next().await {
        let signal = signal?;
        let header = signal.header();
        match header.member().map(|member| member.as_str()) {
            Some("Lock") => requests.send(Request::Lock),
            Some("PrepareForSleep") if signal.body().deserialize::<bool>()? => {
                requests.send(Request::Sleeping(inhibitor.take()));
            }
            Some("PrepareForSleep") => {
                requests.send(Request::Woke);
                inhibitor = Some(inhibit(&bus).await?);
            }
            _ => {}
        }
    }
    Ok(())
}

async fn inhibit(bus: &Connection) -> zbus::Result<OwnedFd> {
    let reason = t!(crate::L10N, "lock-before-sleep-reason");
    let what = ("sleep", "Roof", reason.as_str(), "delay");
    let fd: zbus::OwnedFd = bus
        .call_method(Some(LOGIN), LOGIN_PATH, Some(MANAGER), "Inhibit", &what)
        .await?
        .body()
        .deserialize()?;
    Ok(fd.into())
}
