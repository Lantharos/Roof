use std::env;
use std::os::fd::BorrowedFd;
use std::path::Path;
use std::thread;

use adler::{Feed, Update};
use futures_lite::StreamExt;
use roof_status::outbox::{self, Inbox, Outbox};
use roof_status::peer;
use zbus::message::Type;
use zbus::names::OwnedUniqueName;
use zbus::{Connection, MatchRule, MessageStream};

const OSD: &str = "com.lantharos.Roof.Osd";
const PATH: &str = "/com/lantharos/Roof/Osd";
const PROGRAM: &str = "roof-osd";

pub(crate) struct Osd {
    inbox: Inbox,
}

impl Osd {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let program = env::current_exe()?.with_file_name(PROGRAM);
        thread::Builder::new()
            .name("roof-lock-osd".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(follow(&outbox, &program)) {
                    eprintln!("roof-lock: on-screen notices can't be shown: {error}");
                }
            })?;
        Ok(Self { inbox })
    }
}

impl Feed for Osd {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }
}

async fn follow(outbox: &Outbox, program: &Path) -> zbus::Result<()> {
    let bus = Connection::session().await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(OSD)
        .path(PATH)
        .interface(OSD)
        .build()?;
    let mut signals = MessageStream::for_match_rule(rule, &bus, None).await?;
    let mut trusted: Option<OwnedUniqueName> = None;
    let mut asked: u64 = 0;
    while let Some(signal) = signals.next().await {
        let signal = signal?;
        let header = signal.header();
        let Some(sender) = header.sender() else {
            continue;
        };
        if trusted.as_ref().is_none_or(|known| known != sender) {
            if !peer::runs(&bus, sender, program).await {
                continue;
            }
            trusted = Some(sender.to_owned().into());
        }
        match header.member().map(|member| member.as_str()) {
            Some("Shown") => {
                if let Ok(json) = signal.body().deserialize::<String>() {
                    outbox.send("osd", json);
                }
            }
            Some("PowerMenu") => {
                asked += 1;
                outbox.send("powerMenu", asked.to_string());
            }
            _ => {}
        }
    }
    Ok(())
}
