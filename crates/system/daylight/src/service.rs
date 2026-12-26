use zbus::object_server::InterfaceRef;
use zbus::{Connection, interface};

use crate::inbox::{Message, Messages};

const NAME: &str = "com.lantharos.Settings.NightLight";
const PATH: &str = "/com/lantharos/Settings/NightLight";

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Shown {
    pub(crate) active: bool,
    pub(crate) temperature: u32,
    pub(crate) paused: bool,
    pub(crate) sunrise: f64,
    pub(crate) sunset: f64,
}

struct NightLight {
    shown: Shown,
    messages: Messages,
}

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "com.lantharos.Settings.NightLight")]
impl NightLight {
    #[zbus(property)]
    fn night_light_active(&self) -> bool {
        self.shown.active
    }

    #[zbus(property)]
    fn temperature(&self) -> u32 {
        self.shown.temperature
    }

    #[zbus(property)]
    fn disabled_until_tomorrow(&self) -> bool {
        self.shown.paused
    }

    #[zbus(property)]
    fn set_disabled_until_tomorrow(&mut self, paused: bool) {
        self.messages.send(Message::Pause(paused));
    }

    #[zbus(property)]
    fn sunrise(&self) -> f64 {
        self.shown.sunrise
    }

    #[zbus(property)]
    fn sunset(&self) -> f64 {
        self.shown.sunset
    }
}

pub(crate) struct Service(InterfaceRef<NightLight>);

impl Service {
    pub(crate) async fn serve(
        session: &Connection,
        shown: Shown,
        messages: Messages,
    ) -> zbus::Result<Self> {
        let server = session.object_server();
        server.at(PATH, NightLight { shown, messages }).await?;
        session.request_name(NAME).await?;
        Ok(Self(server.interface(PATH).await?))
    }

    pub(crate) async fn show(&self, next: Shown) -> zbus::Result<()> {
        let emitter = self.0.signal_emitter();
        let mut light = self.0.get_mut().await;
        let before = std::mem::replace(&mut light.shown, next);
        if before.active != next.active {
            light.night_light_active_changed(emitter).await?;
        }
        if before.temperature != next.temperature {
            light.temperature_changed(emitter).await?;
        }
        if before.paused != next.paused {
            light.disabled_until_tomorrow_changed(emitter).await?;
        }
        if before.sunrise != next.sunrise {
            light.sunrise_changed(emitter).await?;
        }
        if before.sunset != next.sunset {
            light.sunset_changed(emitter).await?;
        }
        Ok(())
    }
}
