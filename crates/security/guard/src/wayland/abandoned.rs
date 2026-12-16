use kestrel_protocols::lock::client::kestrel_lock_manager_v1::{self, KestrelLockManagerV1};
use wayland_client::{Connection, Dispatch, QueueHandle};

use crate::wayland::Heard;

impl Dispatch<KestrelLockManagerV1, ()> for Heard {
    fn event(
        heard: &mut Self,
        _: &KestrelLockManagerV1,
        event: kestrel_lock_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_lock_manager_v1::Event::Abandoned = event {
            heard.abandoned = true;
        }
    }
}
