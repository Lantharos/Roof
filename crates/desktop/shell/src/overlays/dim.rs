use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use feeds::outbox::{self, Inbox, Outbox};
use futures_lite::StreamExt;
use serde_json::json;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

const IDLE_FADE_MS: u32 = 10_000;
const FAREWELL_FADE_MS: u32 = 250;
const SESSION_MANAGER: &str = "org.gnome.SessionManager";
const SESSION_MANAGER_PATH: &str = "/org/gnome/SessionManager";

/// The fade to black before the session locks itself or ends.
pub(crate) struct Dim {
    inbox: Inbox,
    fader: Fader,
}

#[derive(Clone)]
pub(crate) struct Fader(Outbox);

impl Fader {
    pub(crate) fn idle(&self, dimmed: bool) {
        self.fade(dimmed.then_some((IDLE_FADE_MS, false)));
    }

    fn farewell(&self, over: bool) {
        self.fade(over.then_some((FAREWELL_FADE_MS, true)));
    }

    fn fade(&self, fade: Option<(u32, bool)>) {
        let json = fade.map(|(ms, farewell)| json!({ "ms": ms, "farewell": farewell }));
        self.0.send("dim", json.unwrap_or_default().to_string());
    }
}

impl Dim {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        if std::env::var_os("ROOF_SESSION_START").is_some() {
            outbox.send("signedIn", true.to_string());
            let snapshot = settings::Snapshot::current();
            if snapshot
                .text("/com/lantharos/luft/lock-screen-transition")
                .as_deref()
                == Some("slide")
                && snapshot
                    .text("/com/lantharos/luft/lock-screen-material")
                    .as_deref()
                    != Some("clear")
            {
                outbox.send("uncover", true.to_string());
            }
        }
        let fader = Fader(outbox);
        let following = fader.clone();
        thread::Builder::new()
            .name("shell-farewell".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow_farewell(&following)) {
                    eprintln!("shell: the end of the session can't be followed: {error}");
                }
            })?;
        Ok(Self { inbox, fader })
    }

    pub(crate) fn fader(&self) -> Fader {
        self.fader.clone()
    }
}

impl Feed for Dim {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }
}

async fn follow_farewell(fader: &Fader) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    let endings = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SESSION_MANAGER)
        .interface(SESSION_MANAGER)
        .path(SESSION_MANAGER_PATH)
        .build()?;
    let mut signals = MessageStream::for_match_rule(endings, &bus, None).await?;
    while let Some(signal) = signals.next().await {
        match signal?.header().member().map(|member| member.as_str()) {
            Some("SessionOver") => fader.farewell(true),
            Some("SessionRunning") => fader.farewell(false),
            _ => {}
        }
    }
    Ok(())
}
