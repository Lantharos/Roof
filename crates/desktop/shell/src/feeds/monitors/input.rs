use kestrel_protocols::input_mode::client::{
    kestrel_input_mode_manager_v1::KestrelInputModeManagerV1 as Manager,
    kestrel_input_mode_v1::{Event, KestrelInputModeV1 as Mode},
};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop, globals::GlobalList};

use super::Layout;

pub(super) fn listen(globals: &GlobalList, qh: &QueueHandle<Layout>) -> Result<Mode, adler::Error> {
    let manager: Manager = globals.bind(qh, 7..=7, ())?;
    let mode = manager.get_input_mode(qh, ());
    manager.destroy();
    Ok(mode)
}

delegate_noop!(Layout: ignore Manager);

impl Dispatch<Mode, ()> for Layout {
    fn event(
        layout: &mut Self,
        _: &Mode,
        event: Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            Event::DirectOutputs { names } => {
                layout.direct = names.lines().map(str::to_owned).collect();
                layout.changed = true;
            }
            Event::OrientationManaged { managed } => {
                layout.orientation_managed = managed != 0;
                layout.changed = true;
            }
            Event::HotCorner { output } => layout.hot_corner = Some(output),
            _ => {}
        }
    }
}
