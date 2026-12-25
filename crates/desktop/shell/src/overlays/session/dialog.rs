use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use async_channel::{Receiver, Sender};
use feeds::outbox::Outbox;
use futures_lite::future;
use i18n::t;
use serde_json::json;
use status::peer::refuse_sandboxed;
use status::screensaver;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, OwnedObjectPath, fdo, interface};

use super::gather::{self, Buses};
use super::{Asked, Choice, Kind, act, update};
use crate::awake;

const NAME: &str = "com.lantharos.Roof.Session";
const PATH: &str = "/org/gnome/SessionManager/EndSessionDialog";
const DIALOG: &str = "session";
const UPDATE: &str = "session-update";
const INSTALL: &str = "session-install";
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
    updates: Sender<()>,
}

fn shown(shown: &Mutex<Shown>) -> MutexGuard<'_, Shown> {
    shown.lock().expect("the dialog stays usable")
}

async fn hide(connection: &Connection, outbox: &Outbox, showing: &Mutex<Shown>) -> bool {
    let Shown { kind, awake } = std::mem::take(&mut *shown(showing));
    outbox.send(DIALOG, "null".into());
    if let Some(cookie) = awake {
        let _ = awake::release(connection, cookie).await;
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
        hide(connection, &self.outbox, &self.shown).await;
        shown(&self.shown).kind = Some(kind);
        self.outbox.send(INSTALL, "null".into());
        self.outbox.send(UPDATE, update::expected().to_string());
        let _ = self.updates.try_send(());
        let asked = Asked {
            kind,
            seconds: seconds_to_stay_open,
            inhibitors,
        };
        let snapshot = gather::snapshot(&self.buses, &asked).await;
        {
            let showing = shown(&self.shown);
            if showing.kind != Some(kind) {
                return Ok(());
            }
            self.outbox.send(DIALOG, snapshot);
        }
        let reason = t!(crate::L10N, "end-session-awake-reason");
        let Ok(cookie) = awake::inhibit(connection, reason, awake::IDLE).await else {
            return Ok(());
        };
        {
            let mut showing = shown(&self.shown);
            if showing.kind == Some(kind) && showing.awake.is_none() {
                showing.awake = Some(cookie);
                return Ok(());
            }
        }
        let _ = awake::release(connection, cookie).await;
        Ok(())
    }

    async fn close(&self, #[zbus(connection)] connection: &Connection) {
        hide(connection, &self.outbox, &self.shown).await;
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
    let (updates, wanted) = async_channel::bounded(1);
    let dialog = EndSessionDialog {
        buses: buses.clone(),
        outbox: outbox.clone(),
        shown: showing.clone(),
        locked: locked.clone(),
        updates,
    };
    let connection = zbus::connection::Builder::session()
        .name(NAME)
        .serve_at(PATH, dialog)
        .build()
        .await?;
    let answering = async {
        while let Ok(choice) = chosen.recv().await {
            if matches!(choice, Choice::Confirm { install: true, .. })
                && shown(&showing).kind.is_some()
            {
                outbox.send(INSTALL, json!("installing").to_string());
                if !act::install_update(&buses).await {
                    outbox.send(INSTALL, json!("failed").to_string());
                    continue;
                }
            }
            if hide(&connection, &outbox, &showing).await {
                emit(&connection, &act::carry_out(&buses, choice).await).await;
            }
        }
        Ok(())
    };
    let following = screensaver::follow(&connection, |active| {
        locked.store(active, Ordering::Relaxed)
    });
    let updating = async {
        while let Ok(()) = wanted.recv().await {
            if let Some(system) = &buses.system
                && let Some(update) = update::staged(system).await
                && shown(&showing).kind.is_some()
            {
                outbox.send(UPDATE, update.to_string());
            }
        }
        Ok(())
    };
    future::or(future::or(answering, updating), following).await
}
