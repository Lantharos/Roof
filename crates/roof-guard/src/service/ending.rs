use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use async_process::{Command, Stdio};
use rustix::process::{Pid, Signal, kill_process};
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, OwnedObjectPath, fdo, interface};

use super::callers::refuse_sandboxed;
use crate::screensaver::Shield;

pub(crate) const PATH: &str = "/org/gnome/SessionManager/EndSessionDialog";
const INTERFACE: &str = "org.gnome.SessionManager.EndSessionDialog";
const KINDS: [&str; 5] = ["logout", "shutdown", "restart", "update-restart", "power"];
const ANSWERS: [&str; 4] = [
    "ConfirmedLogout",
    "ConfirmedShutdown",
    "ConfirmedReboot",
    "Closed",
];

struct Shown {
    kind: u32,
    pid: u32,
}

pub(crate) struct EndSessionDialog {
    program: PathBuf,
    shield: Arc<Shield>,
    shown: Arc<Mutex<Option<Shown>>>,
}

impl EndSessionDialog {
    pub(crate) fn new(program: PathBuf, shield: Arc<Shield>) -> Self {
        Self {
            program,
            shield,
            shown: Arc::default(),
        }
    }

    fn dismiss(&self) {
        if let Some(pid) = shown(&self.shown)
            .take()
            .and_then(|shown| Pid::from_raw(shown.pid as i32))
        {
            let _ = kill_process(pid, Signal::TERM);
        }
    }
}

fn shown(shown: &Mutex<Option<Shown>>) -> MutexGuard<'_, Option<Shown>> {
    shown.lock().expect("the dialog stays usable")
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
            eprintln!("roof-guard: {signal} wasn't announced: {error}");
        }
    }
}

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
        let name = KINDS
            .get(kind as usize)
            .ok_or_else(|| fdo::Error::InvalidArgs("Unknown dialog type requested".into()))?;
        if shown(&self.shown)
            .as_ref()
            .is_some_and(|shown| shown.kind == kind)
        {
            return Ok(());
        }
        if self.shield.locked() {
            return Err(fdo::Error::Failed("The screen is locked".into()));
        }
        self.dismiss();
        let child = Command::new(&self.program)
            .arg(name)
            .arg(seconds_to_stay_open.to_string())
            .args(inhibitors.iter().map(|path| path.as_str()))
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| fdo::Error::Failed(error.to_string()))?;
        let pid = child.id();
        *shown(&self.shown) = Some(Shown { kind, pid });
        let (showing, connection) = (self.shown.clone(), connection.clone());
        thread::Builder::new()
            .name("roof-end-session".into())
            .spawn(move || {
                zbus::block_on(async {
                    let output = child.output().await;
                    let ours = {
                        let mut showing = shown(&showing);
                        let ours = showing.as_ref().is_some_and(|shown| shown.pid == pid);
                        if ours {
                            *showing = None;
                        }
                        ours
                    };
                    if ours {
                        let said = output
                            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
                            .unwrap_or_default();
                        emit(&connection, &said).await;
                    }
                });
            })
            .map_err(|error| fdo::Error::Failed(error.to_string()))?;
        Ok(())
    }

    async fn close(&self, #[zbus(connection)] connection: &Connection) {
        self.dismiss();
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
