use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use futures_lite::{StreamExt, future};
use settings::Snapshot;
use status::peer;
use status::policy::Policy;
use zbus::message::Header;
use zbus::names::OwnedUniqueName;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, DBusError, OwnedVariant, fdo, interface};

use crate::failure::Failure;
use crate::files;
use crate::recorder::{self, Area, Started};

pub(crate) const PATH: &str = "/com/lantharos/Roof/Screencast";
const LOCKDOWN: &str = "/org/gnome/desktop/lockdown/disable-save-to-disk";
const DRAW_CURSOR: &str = "draw-cursor";
const DISPLAY: &str = "output";

type Options = HashMap<String, OwnedVariant>;
type Recorders = Arc<Mutex<HashMap<OwnedUniqueName, recorder::Recorder>>>;

pub(crate) struct Service {
    shell: PathBuf,
    supported: bool,
    recorders: Recorders,
}

impl Service {
    pub(crate) fn new(shell: PathBuf, supported: bool) -> Self {
        Self {
            shell,
            supported,
            recorders: Recorders::default(),
        }
    }

    fn recorders(&self) -> MutexGuard<'_, HashMap<OwnedUniqueName, recorder::Recorder>> {
        self.recorders.lock().expect("never poisoned")
    }

    async fn caller(
        &self,
        header: &Header<'_>,
        connection: &Connection,
    ) -> Result<OwnedUniqueName, Failure> {
        let denied = || {
            Failure::ZBus(
                fdo::Error::AccessDenied("Only the desktop can record the screen here".into())
                    .into(),
            )
        };
        let sender = header.sender().ok_or_else(denied)?;
        if !peer::runs(connection, sender, &self.shell).await {
            return Err(denied());
        }
        Ok(sender.to_owned().into())
    }

    async fn record(
        &self,
        area: Area,
        template: &str,
        options: &Options,
        header: Header<'_>,
        connection: &Connection,
    ) -> Result<(bool, String), Failure> {
        let sender = self.caller(&header, connection).await?;
        if !Policy::read().recording() {
            return Err(Failure::ZBus(
                fdo::Error::AccessDenied("Your organization turned off screen recording".into())
                    .into(),
            ));
        }
        if Snapshot::current().flag(LOCKDOWN, false) {
            return Err(Failure::SaveToDiskDisabled(
                "Saving to disk is disabled".into(),
            ));
        }
        if self.recorders().contains_key(&sender) {
            return Err(Failure::AlreadyRecording(
                "Service is already recording".into(),
            ));
        }
        let cursor = options
            .get(DRAW_CURSOR)
            .and_then(|value| bool::try_from(value).ok())
            .unwrap_or(true);
        let stem = files::stem(template)?;
        let starting = recorder::start(area, cursor, stem);
        self.recorders().insert(sender.clone(), starting.recorder);
        let started = starting
            .started
            .recv()
            .await
            .unwrap_or_else(|_| Err(Failure::recorder("The recorder crashed")));
        let Started {
            path,
            bus,
            failures,
        } = match started {
            Ok(started) => started,
            Err(failure) => {
                self.recorders().remove(&sender);
                return Err(failure);
            }
        };
        match self.recorders().get_mut(&sender) {
            Some(recorder) => recorder.recording(bus),
            None => return Err(Failure::recorder("Stopped before recording started")),
        }
        watch(connection.clone(), sender, self.recorders.clone(), failures);
        Ok((true, path.to_string_lossy().into_owned()))
    }
}

fn watch(
    connection: Connection,
    sender: OwnedUniqueName,
    recorders: Recorders,
    failures: async_channel::Receiver<Failure>,
) {
    thread::spawn(move || {
        zbus::block_on(async {
            let failed = async { failures.recv().await.ok() };
            let vanished = async {
                let bus = fdo::DBusProxy::new(&connection).await.ok()?;
                let mut changes = bus
                    .receive_name_owner_changed_with_args(&[(0, sender.as_str())])
                    .await
                    .ok()?;
                if !bus
                    .name_has_owner(sender.as_ref().into())
                    .await
                    .unwrap_or(false)
                {
                    return None;
                }
                while let Some(change) = changes.next().await {
                    if change.args().is_ok_and(|args| args.new_owner().is_none()) {
                        break;
                    }
                }
                None
            };
            let failure = future::or(failed, vanished).await;
            let recorder = recorders.lock().expect("never poisoned").remove(&sender);
            match (failure, recorder) {
                (Some(failure), _) => {
                    if let Ok(emitter) = SignalEmitter::new(&connection, PATH) {
                        let _ = Service::error(
                            &emitter,
                            failure.name().as_str(),
                            failure.description().unwrap_or_default(),
                        )
                        .await;
                    }
                }
                (None, Some(recorder)) => {
                    let _ = recorder.stop().await;
                }
                (None, None) => {}
            }
        });
    });
}

#[interface(name = "com.lantharos.Roof.Screencast")]
impl Service {
    #[zbus(property)]
    fn screencast_supported(&self) -> bool {
        self.supported
    }

    async fn screencast(
        &self,
        file_template: String,
        options: Options,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(bool, String), Failure> {
        let area = match options
            .get(DISPLAY)
            .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
        {
            Some(name) => Area::Display(name),
            None => Area::Screen,
        };
        self.record(area, &file_template, &options, header, connection)
            .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn screencast_area(
        &self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        file_template: String,
        options: Options,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<(bool, String), Failure> {
        let rect = [x, y, width, height];
        let area = match options
            .get(DISPLAY)
            .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
        {
            Some(name) => Area::OnDisplay(name, rect),
            None => Area::Region(rect),
        };
        self.record(area, &file_template, &options, header, connection)
            .await
    }

    async fn stop_screencast(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> Result<bool, Failure> {
        let sender = self.caller(&header, connection).await?;
        let Some(recorder) = self.recorders().remove(&sender) else {
            return Ok(false);
        };
        recorder.stop().await?;
        Ok(true)
    }

    #[zbus(signal)]
    async fn error(emitter: &SignalEmitter<'_>, name: &str, message: &str) -> zbus::Result<()>;
}
