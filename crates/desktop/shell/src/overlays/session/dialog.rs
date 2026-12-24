use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use async_channel::Receiver;
use feeds::outbox::Outbox;
use status::peer::refuse_sandboxed;
use status::screensaver;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, OwnedObjectPath, fdo, interface};

use super::gather::{self, Buses};
use super::{Asked, Choice, Kind, act};

const NAME: &str = "com.lantharos.Roof.Session";
const PATH: &str = "/org/gnome/SessionManager/EndSessionDialog";
const INTERFACE: &str = "org.gnome.SessionManager.EndSessionDialog";
const ANSWERS: [&str; 4] = [
    "ConfirmedLogout",
    "ConfirmedShutdown",
    "ConfirmedReboot",
    "Closed",
];

#[derive(Default)]
struct Shown {
    kind: Option<Kind>,
    awake: Option<u32>,
}

struct EndSessionDialog {
    buses: Arc<Buses>,
    outbox: Outbox,
    shown: Arc<Mutex<Shown>>,
    locked: Arc<AtomicBool>,
}

fn shown(shown: &Mutex<Shown>) -> MutexGuard<'_, Shown> {
    shown.lock().expect("the dialog stays usable")
}

impl EndSessionDialog {
    async fn hide(&self) {
        hide(&self.buses, &self.outbox, &self.shown).await;
    }
}

async fn hide(buses: &Buses, outbox: &Outbox, showing: &Mutex<Shown>) -> bool {
    let Shown { kind, awake } = std::mem::take(&mut *shown(showing));
    outbox.send("session", "null".into());
    if let Some(cookie) = awake {
        act::let_sleep(buses, cookie).await;
    }
    kind.is_some()
}

async fn emit(connection: &Connection, answer: &str) {
    let signals = match answer {
        "Canceled" => &["Canceled", "Closed"][..],
        answer if ANSWERS.contains(&answer) => &[answer][..],
        _ => &["Closed"][..],
    };
    for signal in signals {
        if let Err(error) = connection
            .emit_signal(None::<()>, PATH, INTERFACE, *signal, &())
            .await
        {
            eprintln!("shell: {signal} wasn't announced: {error}");
        }
    }
}

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "org.gnome.SessionManager.EndSessionDialog")]
impl EndSessionDialog {
    async fn open(
        &self,
        kind: u32,
        _timestamp: u32,
        seconds_to_stay_open: u32,
        inhibitors: Vec<OwnedObjectPath>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<()> {
        refuse_sandboxed(
            &header,
            connection,
            "Sandboxed apps can't ask to end the session",
        )
        .await?;
        let kind = Kind::numbered(kind)
            .ok_or_else(|| fdo::Error::InvalidArgs("Unknown dialog type requested".into()))?;
        if shown(&self.shown).kind == Some(kind) {
            return Ok(());
        }
        if self.locked.load(Ordering::Relaxed) {
            return Err(fdo::Error::Failed("The screen is locked".into()));
        }
        self.hide().await;
        shown(&self.shown).kind = Some(kind);
        let asked = Asked {
            kind,
            seconds: seconds_to_stay_open,
            inhibitors,
        };
        let snapshot = gather::snapshot(&self.buses, &asked).await;
        let awake = act::keep_awake(&self.buses).await;
        let stale = {
            let mut showing = shown(&self.shown);
            let current = showing.kind == Some(kind);
            if current {
                showing.awake = awake;
                self.outbox.send("session", snapshot);
            }
            awake.filter(|_| !current)
        };
        if let Some(cookie) = stale {
            act::let_sleep(&self.buses, cookie).await;
        }
        Ok(())
    }

    async fn close(&self, #[zbus(connection)] connection: &Connection) {
        self.hide().await;
        emit(connection, "Closed").await;
    }

    #[zbus(signal)]
    async fn confirmed_logout(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn confirmed_reboot(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn confirmed_shutdown(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn canceled(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn closed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}

pub(super) async fn serve(outbox: Outbox, chosen: Receiver<Choice>) -> zbus::Result<()> {
    let buses = Arc::new(Buses::connect().await);
    let showing = Arc::new(Mutex::new(Shown::default()));
    let locked = Arc::new(AtomicBool::new(false));
    let dialog = EndSessionDialog {
        buses: buses.clone(),
        outbox: outbox.clone(),
        shown: showing.clone(),
        locked: locked.clone(),
    };
    let connection = zbus::connection::Builder::session()
        .name(NAME)
        .serve_at(PATH, dialog)
        .build()
        .await?;
    let answering = async {
        while let Ok(choice) = chosen.recv().await {
            if hide(&buses, &outbox, &showing).await {
                emit(&connection, &act::carry_out(&buses, choice).await).await;
            }
        }
        Ok(())
    };
    let following = screensaver::follow(&connection, |active| {
        locked.store(active, Ordering::Relaxed)
    });
    futures_lite::future::or(answering, following).await
}
