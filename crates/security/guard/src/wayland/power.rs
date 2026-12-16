use kestrel_protocols::display_power::client::kestrel_display_power_manager_v1::KestrelDisplayPowerManagerV1;
use kestrel_protocols::display_power::client::kestrel_display_power_v1::KestrelDisplayPowerV1;
use wayland_client::delegate_noop;

use crate::wayland::Heard;

delegate_noop!(Heard: ignore KestrelDisplayPowerManagerV1);
delegate_noop!(Heard: ignore KestrelDisplayPowerV1);
