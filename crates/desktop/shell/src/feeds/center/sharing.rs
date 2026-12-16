use std::os::fd::{AsFd, BorrowedFd};

use adler::{Feed, Update};
use kestrel_protocols::screen_sharing::client::kestrel_screen_sharing_v1::{
    self, KestrelScreenSharingV1,
};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};

/// Whether the screen is being shared, so notifications can stay quiet.
pub(crate) struct Sharing {
    connection: Connection,
    queue: EventQueue<Seen>,
    seen: Seen,
    _sharing: KestrelScreenSharingV1,
}

#[derive(Default)]
struct Seen {
    active: bool,
    changed: bool,
}

impl Sharing {
    pub(crate) fn connect() -> Result<Self, adler::Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<Seen>(&connection)?;
        let sharing = globals.bind(&queue.handle(), 1..=1, ())?;
        connection.flush()?;
        Ok(Self {
            connection,
            queue,
            seen: Seen::default(),
            _sharing: sharing,
        })
    }
}

impl Feed for Sharing {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.connection.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        if let Some(guard) = self.queue.prepare_read() {
            let _ = guard.read();
        }
        let _ = self.queue.dispatch_pending(&mut self.seen);
        if !std::mem::take(&mut self.seen.changed) {
            return Vec::new();
        }
        vec![Update {
            topic: "sharing",
            json: self.seen.active.to_string(),
        }]
    }
}

impl Dispatch<KestrelScreenSharingV1, ()> for Seen {
    fn event(
        seen: &mut Self,
        _: &KestrelScreenSharingV1,
        event: kestrel_screen_sharing_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_screen_sharing_v1::Event::Sharing { active } = event {
            seen.active = active != 0;
            seen.changed = true;
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Seen {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
