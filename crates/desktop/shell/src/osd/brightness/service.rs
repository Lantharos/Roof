use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, mpsc::Sender};

use luft_identity::caller;
use status::bus;
use zbus::{Connection, fdo, message::Header, object_server::SignalEmitter};

use super::{Brightness, Displays, Step};

const NAME: &str = "com.lantharos.Roof.Brightness";
const PATH: &str = "/com/lantharos/Roof/Brightness";

type Readings = (BTreeMap<String, f64>, Vec<String>, Vec<String>);

#[derive(Default, Clone)]
struct Levels(Arc<Mutex<Readings>>);

struct Control {
    sender: Sender<Brightness>,
    levels: Levels,
}

#[zbus::interface(name = "com.lantharos.Roof.Brightness")]
impl Control {
    #[zbus(property)]
    fn levels(&self) -> Readings {
        self.levels.0.lock().expect("brightness levels").clone()
    }

    async fn set_level(
        &self,
        output: String,
        value: f64,
        #[zbus(connection)] bus: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<()> {
        caller::refuse_sandboxed(bus, &header).await?;
        if !(0.0..=1.0).contains(&value)
            || !self
                .levels
                .0
                .lock()
                .expect("brightness levels")
                .0
                .contains_key(&output)
        {
            return Err(fdo::Error::InvalidArgs(i18n::t!(
                crate::L10N,
                "displays-configuration-unavailable"
            )));
        }
        self.sender
            .send(Brightness::Step(Step::Set(value), Some(output)))
            .map_err(|err| fdo::Error::Failed(err.to_string()))
    }
}

pub(super) struct Service {
    levels: Levels,
    changed: async_channel::Sender<()>,
}

impl Service {
    pub(super) fn start(sender: Sender<Brightness>) -> Self {
        let levels = Levels::default();
        let control = Control {
            levels: levels.clone(),
            sender,
        };
        let (changed, changes) = async_channel::bounded(1);
        bus::run("the brightness of displays isn't offered", move || {
            serve(control, changes)
        });
        Self { levels, changed }
    }
}

async fn serve(control: Control, changes: async_channel::Receiver<()>) -> zbus::Result<()> {
    let session = bus::serve(NAME, PATH, control).await?;
    let emitter = SignalEmitter::new(&session, PATH)?;
    let control = session
        .object_server()
        .interface::<_, Control>(PATH)
        .await?;
    while changes.recv().await.is_ok() {
        control.get().await.levels_changed(&emitter).await?;
    }
    Ok(())
}

impl Displays {
    pub(super) fn report_levels(&self) {
        let mut reported = self.service.levels.0.lock().expect("brightness levels");
        let mut failed = self.unresponsive.clone();
        let mut ready = BTreeMap::new();
        for scale in &self.scales {
            if self
                .ddc
                .get(&scale.output)
                .is_some_and(|d| d.unresponsive())
            {
                failed.push(scale.output.clone());
            } else {
                ready.insert(scale.output.clone(), scale.value);
            }
        }
        let next = (ready, failed, self.unsupported.clone());
        if *reported == next {
            return;
        }
        *reported = next;
        let _ = self.service.changed.try_send(());
    }
}
