use std::thread;

use futures_lite::StreamExt;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use crate::requests::{Request, Requests};

const SESSION_MANAGER: &str = "org.gnome.SessionManager";
const SESSION_MANAGER_PATH: &str = "/org/gnome/SessionManager";

pub(crate) fn follow(bus: Connection, requests: Requests) -> std::io::Result<()> {
    thread::Builder::new()
        .name("roof-guard-farewell".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(watch(&bus, &requests)) {
                eprintln!("roof-guard: the end of the session can't be followed: {error}");
            }
        })?;
    Ok(())
}

async fn watch(bus: &Connection, requests: &Requests) -> zbus::Result<()> {
    let endings = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SESSION_MANAGER)
        .interface(SESSION_MANAGER)
        .path(SESSION_MANAGER_PATH)
        .build()?;
    let mut signals = MessageStream::for_match_rule(endings, bus, None).await?;
    while let Some(signal) = signals.next().await {
        let signal = signal?;
        match signal.header().member().map(|member| member.as_str()) {
            Some("SessionOver") => requests.send(Request::Farewell(true)),
            Some("SessionRunning") => requests.send(Request::Farewell(false)),
            _ => {}
        }
    }
    Ok(())
}
