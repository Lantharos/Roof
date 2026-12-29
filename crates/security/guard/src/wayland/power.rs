use kestrel_protocols::display_power::client::kestrel_display_power_manager_v1::KestrelDisplayPowerManagerV1;
use kestrel_protocols::display_power::client::kestrel_display_power_v1::{
    self, KestrelDisplayPowerV1, Mode,
};
use wayland_client::{Connection, Dispatch, QueueHandle, WEnum, delegate_noop};

use crate::wayland::Heard;

delegate_noop!(Heard: ignore KestrelDisplayPowerManagerV1);

impl Dispatch<KestrelDisplayPowerV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        _: &KestrelDisplayPowerV1,
        event: kestrel_display_power_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_display_power_v1::Event::Mode {
            mode: WEnum::Value(mode),
        } = event
        {
            heard.displays_on = Some(mode == Mode::On);
        }
    }
}
