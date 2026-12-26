use std::sync::{Arc, Mutex, MutexGuard};

use adler::Update;
use kestrel_protocols::display_hold::client::{
    kestrel_display_hold_manager_v1::KestrelDisplayHoldManagerV1 as Manager,
    kestrel_display_hold_v1::KestrelDisplayHoldV1 as Hold,
};
use serde_json::json;
use wayland_client::globals::GlobalList;
use wayland_client::protocol::wl_callback::{Event, WlCallback};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};

use super::Layout;

const SECONDS: u32 = 20;

#[derive(Clone)]
pub(super) enum Question {
    Asked { display: Option<String> },
    Answered,
}

/// An arrangement Kestrel only remembers once the person says they can use it.
#[derive(Clone)]
pub(super) struct Trial {
    manager: Manager,
    queue: QueueHandle<Layout>,
    hold: Arc<Mutex<Option<Hold>>>,
}

impl Trial {
    pub(super) fn listen(
        globals: &GlobalList,
        queue: QueueHandle<Layout>,
    ) -> Result<Self, adler::Error> {
        Ok(Self {
            manager: globals.bind(&queue, 1..=1, ())?,
            queue,
            hold: Arc::default(),
        })
    }

    fn hold(&self) -> MutexGuard<'_, Option<Hold>> {
        self.hold.lock().expect("display hold")
    }

    pub(super) fn begin(&self) -> bool {
        let mut hold = self.hold();
        let replaced = hold.replace(self.manager.hold(&self.queue, ()));
        if let Some(replaced) = &replaced {
            replaced.destroy();
        }
        replaced.is_none()
    }

    pub(super) fn abandon(&self) {
        if let Some(hold) = self.hold().take() {
            hold.destroy();
        }
    }

    pub(super) fn answer(&self, connection: &Connection, keep: bool) {
        if let Some(hold) = self.hold().take() {
            if keep {
                hold.keep();
            } else {
                hold.destroy();
            }
            connection.display().sync(&self.queue, ());
        }
    }
}

impl Question {
    pub(super) fn update(&self) -> Update {
        let json = match self {
            Self::Asked { display } => json!({"display": display, "seconds": SECONDS}),
            Self::Answered => json!(null),
        };
        Update {
            topic: "display-change",
            json: json.to_string(),
        }
    }
}

impl Dispatch<WlCallback, ()> for Layout {
    fn event(
        layout: &mut Self,
        _: &WlCallback,
        event: Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Event::Done { .. } = event {
            layout.question = Some(Question::Answered);
        }
    }
}

delegate_noop!(Layout: Manager);
delegate_noop!(Layout: Hold);
