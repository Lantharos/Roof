use std::sync::{Arc, Mutex};

use super::trial::{Question, Trial};
use super::{Head, Layout, Manager, Resolution, head::AdaptiveSyncState};
use luft_identity::caller;
use status::bus;
use wayland_client::{Connection, QueueHandle, protocol::wl_output::Transform};
use zbus::{fdo, message::Header, object_server::SignalEmitter};

const NAME: &str = "com.lantharos.Roof.Displays";
const PATH: &str = "/com/lantharos/Roof/Displays";

type Identity = (String, String, String, String);
type Mode = (String, i32, i32, i32, bool, bool, bool);
type Position = (i32, i32, f64, u32);
type Monitor = (Identity, bool, bool, bool, Position, Vec<Mode>);
type Group = (i32, i32, f64, u32, Vec<(String, String)>);
pub(super) type Reply = Option<Applying>;

pub(super) struct Applying {
    pub(super) applied: async_channel::Sender<bool>,
    pub(super) question: Option<Question>,
}

pub(super) struct Service {
    login: async_channel::Sender<()>,
    layout: Arc<Mutex<Layout>>,
    changed: async_channel::Sender<()>,
}

struct Displays {
    layout: Arc<Mutex<Layout>>,
    queue: QueueHandle<Layout>,
    manager: Manager,
    connection: Connection,
    trial: Trial,
}

impl Service {
    pub(super) fn start(
        queue: QueueHandle<Layout>,
        manager: Manager,
        connection: Connection,
        trial: Trial,
    ) -> Self {
        let layout = Arc::new(Mutex::new(Layout::default()));
        let displays = Displays {
            layout: layout.clone(),
            queue,
            manager,
            connection,
            trial,
        };
        let (changed, changes) = async_channel::bounded(1);
        bus::run("displays can't be arranged", move || {
            serve(displays, changes)
        });
        Self {
            layout,
            changed,
            login: super::login::follow(),
        }
    }

    pub(super) fn share_with_login(&self) {
        let _ = self.login.try_send(());
    }

    pub(super) fn publish(&self, layout: &Layout) {
        self.share_with_login();
        self.layout
            .lock()
            .expect("display snapshot")
            .clone_from(layout);
        let _ = self.changed.try_send(());
    }
}

async fn serve(displays: Displays, changes: async_channel::Receiver<()>) -> zbus::Result<()> {
    let session = bus::serve(NAME, PATH, displays).await?;
    let emitter = SignalEmitter::new(&session, PATH)?;
    while changes.recv().await.is_ok() {
        Displays::changed(&emitter).await?;
    }
    Ok(())
}

impl Head {
    fn variants(&self) -> impl Iterator<Item = (Mode, &Resolution)> {
        self.modes
            .iter()
            .enumerate()
            .flat_map(move |(index, mode)| {
                let current = self.current.as_ref() == Some(&mode.resolution);
                [false, true]
                    .into_iter()
                    .filter(move |variable| !variable || self.adaptive.is_some())
                    .map(move |variable| {
                        let id = format!("{index}:{}", u8::from(variable));
                        let selected = current && self.adaptive.unwrap_or(false) == variable;
                        (
                            (
                                id,
                                mode.size.0,
                                mode.size.1,
                                mode.refresh,
                                mode.preferred,
                                selected,
                                variable,
                            ),
                            &mode.resolution,
                        )
                    })
            })
    }

    fn report(&self, direct: bool) -> Monitor {
        let identity = (
            self.name.clone(),
            self.make.clone(),
            self.model.clone(),
            self.serial.clone(),
        );
        let position = (
            self.position.0,
            self.position.1,
            self.scale,
            self.transform as u32,
        );
        (
            identity,
            self.built_in,
            self.enabled,
            direct,
            position,
            self.variants().map(|(mode, _)| mode).collect(),
        )
    }
}

struct Enabled<'a> {
    head: &'a Head,
    mode: &'a Resolution,
    variable: bool,
    position: (i32, i32),
    transform: Transform,
    scale: f64,
}

impl Enabled<'_> {
    fn untried(&self) -> bool {
        let head = self.head;
        !head.enabled
            || head.current.as_ref() != Some(self.mode)
            || head.scale != self.scale
            || head.transform != self.transform
            || head.adaptive.unwrap_or(false) != self.variable
    }
}

fn invalid() -> fdo::Error {
    fdo::Error::InvalidArgs(i18n::t!(crate::L10N, "displays-configuration-unavailable"))
}

impl Layout {
    fn question_about(&self, enabled: &[Enabled]) -> Option<Question> {
        let untried = enabled.iter().find(|item| item.untried());
        let turned_off = self.heads.iter().any(|head| {
            head.enabled && !enabled.iter().any(|item| item.head.display == head.display)
        });
        (untried.is_some() || turned_off).then(|| Question::Asked {
            display: untried.map(|item| item.head.name.clone()),
        })
    }

    fn resolve(&self, serial: u32, groups: Vec<Group>) -> fdo::Result<Vec<Enabled<'_>>> {
        if self.serial != serial || groups.is_empty() {
            return Err(invalid());
        }
        let mut enabled = Vec::new();
        for (x, y, scale, rotation, outputs) in groups {
            if !(scale > 0. && scale <= 4.) || outputs.is_empty() {
                return Err(invalid());
            }
            let transform = Transform::try_from(rotation).map_err(|_| invalid())?;
            for (name, id) in outputs {
                let head = self
                    .heads
                    .iter()
                    .find(|h| h.name == name)
                    .ok_or_else(invalid)?;
                if enabled.iter().any(|e: &Enabled| e.head.name == name) {
                    return Err(invalid());
                }
                let ((.., variable), mode) = head
                    .variants()
                    .find(|(m, _)| m.0 == id)
                    .ok_or_else(invalid)?;
                enabled.push(Enabled {
                    head,
                    mode,
                    variable,
                    position: (x, y),
                    transform,
                    scale,
                });
            }
        }
        Ok(enabled)
    }
}

#[zbus::interface(name = "com.lantharos.Roof.Displays")]
impl Displays {
    fn state(&self) -> (u32, bool, Vec<Monitor>) {
        let layout = self.layout.lock().expect("display snapshot");
        let monitors = layout
            .heads
            .iter()
            .map(|h| h.report(layout.direct.contains(&h.name)))
            .collect();
        (layout.serial, layout.orientation_managed, monitors)
    }

    #[zbus(signal)]
    async fn changed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    async fn apply(
        &self,
        serial: u32,
        groups: Vec<Group>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &zbus::Connection,
    ) -> fdo::Result<()> {
        caller::refuse_sandboxed(bus, &header).await?;
        let (applied, answer) = async_channel::bounded(1);
        let mut began = false;
        {
            let layout = self.layout.lock().expect("display snapshot");
            let enabled = layout.resolve(serial, groups)?;
            let question = layout.question_about(&enabled);
            if question.is_some() {
                began = self.trial.begin();
            }
            let config = self.manager.create_configuration(
                serial,
                &self.queue,
                Some(Applying { applied, question }),
            );
            for item in &enabled {
                let head = config.enable_head(&item.head.display, &self.queue, ());
                head.set_mode(item.mode);
                head.set_position(item.position.0, item.position.1);
                head.set_scale(item.scale);
                head.set_transform(item.transform);
                if item.head.adaptive.is_some() {
                    head.set_adaptive_sync(if item.variable {
                        AdaptiveSyncState::Enabled
                    } else {
                        AdaptiveSyncState::Disabled
                    });
                }
            }
            for head in &layout.heads {
                if !enabled.iter().any(|e| e.head.display == head.display) {
                    config.disable_head(&head.display);
                }
            }
            config.apply();
            self.connection
                .flush()
                .map_err(|error| fdo::Error::Failed(error.to_string()))?;
        }
        if answer.recv().await != Ok(true) {
            if began {
                self.trial.abandon();
                let _ = self.connection.flush();
            }
            return Err(invalid());
        }
        Ok(())
    }
}
