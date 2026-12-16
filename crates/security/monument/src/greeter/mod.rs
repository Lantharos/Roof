mod look;
mod people;
mod sessions;
mod state;

use std::env;
use std::os::fd::BorrowedFd;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use adler::{AppOptions, Feed, Role, Update, run_script};
use async_channel::{Receiver, Sender};
use async_io::Timer;
use auth::{Authenticator, Conversation, Fingerprint};
use futures_lite::{StreamExt, future};
use i18n::LocaleFeed;
use serde_json::{Value, json};
use settings::{AccessibilityFeed, DesktopFeed};
use status::battery::BatteryFeed;
use status::outbox::{self, Inbox, Outbox};
use zbus::Connection;

use crate::L10N;
use crate::backdrop::Backdrop;
use crate::power::Power;
use crate::session::follow_wakes;
use state::{Policy, State};

const GREETD_SOCKET: &str = "GREETD_SOCK";
const GREETER: &str = "com.lantharos.Greeter1";
const GREETER_PATH: &str = "/com/lantharos/Greeter1";
const ASLEEP_AFTER_MS: u64 = 120_000;

/// The login screen: the lock screen's look and sign-in, for whoever picks
/// their account, starting their session through greetd.
pub(crate) fn run() -> Result<(), adler::Error> {
    let socket =
        PathBuf::from(env::var_os(GREETD_SOCKET).ok_or("the login screen runs without greetd")?);
    let greetd = socket.clone();
    run_script(
        AppOptions {
            role: Role::Lock,
            width: 0,
            height: 0,
            list_toplevels: false,
            reopen_lost: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/greeter.js")),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(DesktopFeed::new()?),
            Box::new(AccessibilityFeed::new()?),
            Box::new(Backdrop::start()?),
            Box::new(Fingerprint::start(None, move || {
                Authenticator::greetd(greetd.clone())
            })?),
            Box::new(Conversation::start(
                "sign-in",
                None,
                Authenticator::greetd(socket),
            )?),
            Box::new(Greeter::start()?),
            Box::new(Power::holding_button()),
            Box::new(BatteryFeed::start()?),
        ],
    )
}

enum Request {
    Show(Option<u32>),
    Remember {
        user: String,
        session: String,
        method: String,
    },
}

struct Greeter {
    inbox: Inbox,
    requests: Sender<Request>,
}

impl Greeter {
    fn start() -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (requests, received) = async_channel::unbounded();
        outbox.send(
            "shade",
            json!({ "dark": false, "awake": true, "idle": ASLEEP_AFTER_MS }).to_string(),
        );
        let state = State::open();
        let system = zbus::block_on(Connection::system())?;
        zbus::block_on(announce(&system, &state, &outbox));
        thread::Builder::new()
            .name("monument-greeter".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(serve(&system, &state, &outbox, &received)) {
                    eprintln!("monument: the login screen stopped following the system: {error}");
                }
            })?;
        Ok(Self { inbox, requests })
    }
}

impl Feed for Greeter {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "greeter" {
            return false;
        }
        let Ok(asked) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let text = |key: &str| asked[key].as_str().unwrap_or_default().to_owned();
        let request = match asked["do"].as_str() {
            Some("show") => Request::Show(
                asked["uid"]
                    .as_u64()
                    .and_then(|uid| u32::try_from(uid).ok()),
            ),
            Some("remember") => Request::Remember {
                user: text("user"),
                session: text("session"),
                method: text("method"),
            },
            _ => return false,
        };
        let _ = self.requests.try_send(request);
        false
    }
}

async fn announce(system: &Connection, state: &State, outbox: &Outbox) {
    let config = state.config();
    let policy = Policy::read();
    let people = people::list(system)
        .await
        .inspect_err(|error| eprintln!("monument: the accounts can't be listed: {error}"))
        .unwrap_or_default();
    let mut shown = people::listed(&people, &config, &policy);
    shown["sessions"] = sessions::installed();
    shown["defaultSession"] = config.default_session.into();
    shown["language"] = policy.language.into();
    outbox.send("greeter", shown.to_string());
}

enum Heard {
    Asked(Request),
    Accounts,
    Restyle,
    Ended,
}

async fn serve(
    system: &Connection,
    state: &State,
    outbox: &Outbox,
    requests: &Receiver<Request>,
) -> zbus::Result<()> {
    let session = Connection::session().await?;
    let mut accounts = people::changes(system).await?;
    let wakes = follow_wakes(system, outbox);
    let listen = async {
        let mut shown = None;
        let mut restyle: Option<Duration> = None;
        loop {
            let asked = async { requests.recv().await.map_or(Heard::Ended, Heard::Asked) };
            let changed = async {
                accounts
                    .next()
                    .await
                    .map_or(Heard::Ended, |_| Heard::Accounts)
            };
            let timed = async {
                match restyle {
                    Some(after) => {
                        Timer::after(after).await;
                        Heard::Restyle
                    }
                    None => future::pending().await,
                }
            };
            let uid = match future::or(asked, future::or(changed, timed)).await {
                Heard::Asked(Request::Show(uid)) => uid,
                Heard::Restyle => shown,
                Heard::Asked(Request::Remember {
                    user,
                    session,
                    method,
                }) => {
                    let remembered = system
                        .call_method(
                            Some(GREETER),
                            GREETER_PATH,
                            Some(GREETER),
                            "RememberSession",
                            &(&user, &session, &method),
                        )
                        .await;
                    if let Err(error) = remembered {
                        eprintln!("monument: the session choice wasn't remembered: {error}");
                    }
                    outbox.send("remembered", json!(user).to_string());
                    continue;
                }
                Heard::Accounts => {
                    announce(system, state, outbox).await;
                    continue;
                }
                Heard::Ended => return Ok(()),
            };
            shown = uid;
            restyle = look::show(system, &session, state, uid)
                .await
                .inspect_err(|error| {
                    eprintln!("monument: the login screen's look didn't change: {error}")
                })
                .ok()
                .flatten();
        }
    };
    let (woke, listened) = future::zip(wakes, listen).await;
    woke.and(listened)
}
