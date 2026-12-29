mod keyboard;
mod look;
mod people;
mod state;

use std::env;
use std::os::fd::BorrowedFd;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use adler::{AppOptions, Feed, Role, Update, run_script};
use async_channel::{Receiver, Sender};
use async_io::Timer;
use auth::{Authenticator, Conversation, Picked, Scans, Ways};
use backdrop::Backdrop;
use feeds::LocaleFeed;
use feeds::battery::BatteryFeed;
use feeds::outbox::{self, Inbox, Outbox};
use feeds::{AccessibilityFeed, Clock, DesktopFeed};
use futures_lite::{StreamExt, future};
use futures_util::future::join_all;
use luft_sessions::Session;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use crate::L10N;
use crate::power::Power;
use crate::session::{LOGIN, MANAGER};
use state::{Policy, State};

const GREETD_SOCKET: &str = "GREETD_SOCK";
const GREETER: &str = "com.lantharos.Greeter1";
const GREETER_PATH: &str = "/com/lantharos/Greeter1";
const ASLEEP_AFTER_MS: u64 = 120_000;
const ANSWERED_WITHIN: Duration = Duration::from_secs(25);

/// The login screen: the lock screen's look and sign-in, for whoever picks
/// their account, starting their session through greetd.
pub(crate) fn run() -> Result<(), adler::Error> {
    let socket =
        PathBuf::from(env::var_os(GREETD_SOCKET).ok_or("the login screen runs without greetd")?);
    let picked = Picked::default();
    run_script(
        AppOptions {
            role: Role::Lock,
            width: 0,
            height: 0,
            list_toplevels: false,
            reopen_lost: false,
        },
        adler::interface!("greeter"),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(crate::recovery::Recovery::default()),
            Box::new(::feeds::Startup::default()),
            Box::new(DesktopFeed::new()?),
            Box::new(Clock::new()?),
            Box::new(::keyboard::Layouts::default()),
            Box::new(AccessibilityFeed::new()?),
            Box::new(Backdrop::tinting()?),
            Box::new(Scans::start()?),
            Box::new(Conversation::start(
                "sign-in",
                None,
                Authenticator::greetd(socket, picked.clone()),
            )?),
            Box::new(Greeter::start(picked)?),
            Box::new(Power::holding_button()?),
            Box::new(BatteryFeed::start()?),
        ],
    )
}

enum Request {
    Show(Option<u32>),
    Typed(String),
    Remember {
        user: String,
        session: String,
        method: String,
    },
}

struct Greeter {
    inbox: Inbox,
    requests: Sender<Request>,
    picked: Picked,
}

impl Greeter {
    fn start(picked: Picked) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (requests, received) = async_channel::unbounded();
        outbox.send(
            "shade",
            json!({ "awake": true, "idle": ASLEEP_AFTER_MS }).to_string(),
        );
        thread::Builder::new()
            .name("monument-greeter".into())
            .spawn(move || {
                let system = zbus::block_on(reach_system()).unwrap_or_else(|error| {
                    eprintln!("monument: the login screen can't reach the system: {error}");
                    std::process::exit(1)
                });
                let state = State::open();
                let served = zbus::block_on(async {
                    announce(&system, &state, &outbox).await;
                    serve(&system, &state, &outbox, &received).await
                });
                if let Err(error) = served {
                    eprintln!("monument: the login screen stopped following the system: {error}");
                }
            })?;
        Ok(Self {
            inbox,
            requests,
            picked,
        })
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
            Some("typed") => Request::Typed(text("user")),
            Some("way") => {
                self.picked.pick(&text("way"));
                return false;
            }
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

/// The system bus, where a service that never answers can't hold up the login screen.
async fn reach_system() -> zbus::Result<Connection> {
    zbus::connection::Builder::system()
        .method_timeout(ANSWERED_WITHIN)
        .build()
        .await
}

async fn announce(system: &Connection, state: &State, outbox: &Outbox) {
    let config = state.config();
    let policy = Policy::read();
    let people = people::list(system)
        .await
        .inspect_err(|error| eprintln!("monument: the accounts can't be listed: {error}"))
        .unwrap_or_default();
    let listed = people::listed(&people, &config, &policy);
    let shown = join_all(
        listed
            .people
            .iter()
            .map(|person| described(system, state, person)),
    )
    .await;
    let mut sessions = luft_sessions::discover();
    let default_session = luft_sessions::preferred(&sessions, &config.default_session)
        .map(|session| session.id.clone());
    sessions.sort_by(|a, b| a.name.cmp(&b.name));
    let announced = json!({
        "people": shown,
        "chosen": listed.last,
        "others": listed.others,
        "sessions": sessions.iter().map(started).collect::<Vec<_>>(),
        "defaultSession": default_session,
        "language": policy.language,
    });
    outbox.send("greeter", announced.to_string());
}

/// A session with the command and environment greetd starts it with.
fn started(session: &Session) -> Value {
    json!({
        "id": session.id,
        "name": session.name,
        "command": ["systemd-cat", format!("--identifier={}", session.id), session.command()],
        "environment": session.environment(),
    })
}

async fn described(system: &Connection, state: &State, person: &people::Person) -> Value {
    let ways = Ways::of(system, person.uid).await;
    person.json(ways.list(), state.method(person.uid))
}

/// How `uid` signs in now, in case they changed it since the list was made.
async fn tell_ways(system: &Connection, outbox: &Outbox, uid: u32) {
    let ways = Ways::of(system, uid).await;
    outbox.send(
        "ways",
        json!({ "uid": uid, "ways": ways.list() }).to_string(),
    );
}

async fn follow_wakes(system: &Connection, outbox: &Outbox) -> zbus::Result<()> {
    let sleeps = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(LOGIN)
        .interface(MANAGER)
        .member("PrepareForSleep")
        .build()?;
    let mut sleeps = MessageStream::for_match_rule(sleeps, system, None).await?;
    let mut wakes = 0u32;
    while let Some(message) = sleeps.next().await {
        if matches!(message?.body().deserialize::<bool>(), Ok(false)) {
            wakes += 1;
            outbox.send("wake", wakes.to_string());
        }
    }
    Ok(())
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
    keyboard::follow_system(system, &session, state.config().num_lock)
        .await
        .unwrap_or_else(|error| eprintln!("monument: the keyboard layouts weren't set: {error}"));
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
                Heard::Asked(Request::Show(uid)) => {
                    if let Some(uid) = uid {
                        tell_ways(system, outbox, uid).await;
                    }
                    uid
                }
                Heard::Asked(Request::Typed(user)) => {
                    let person = people::named(system, &user).await;
                    let described = match &person {
                        Some(person) => described(system, state, person).await,
                        None => Value::Null,
                    };
                    outbox.send(
                        "typed",
                        json!({ "user": user, "person": described }).to_string(),
                    );
                    person.map(|person| person.uid)
                }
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
                    outbox.send("remembered", json!({ "user": user }).to_string());
                    continue;
                }
                Heard::Accounts => {
                    announce(system, state, outbox).await;
                    continue;
                }
                Heard::Ended => return Ok(()),
            };
            shown = uid;
            let (wallpapers, until_change) = look::show(system, &session, state, uid)
                .await
                .inspect_err(|error| {
                    eprintln!("monument: the login screen's look didn't change: {error}")
                })
                .unwrap_or_default();
            restyle = until_change;
            outbox.send("dressed", json!({ "wallpapers": wallpapers }).to_string());
        }
    };
    let (woke, listened) = future::zip(wakes, listen).await;
    woke.and(listened)
}
