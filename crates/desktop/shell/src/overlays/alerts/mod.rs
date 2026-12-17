mod access;
mod listen;

use std::os::fd::{AsFd, BorrowedFd};
use std::sync::mpsc::Sender;

use adler::{Feed, Update};
use kestrel_protocols::access::client::kestrel_access_v1::KestrelAccessV1;
use kestrel_protocols::alert_shell::client::kestrel_alert_shell_v1::KestrelAlertShellV1;
use serde::Deserialize;
use wayland_client::globals::registry_queue_init;
use wayland_client::{Connection, EventQueue};

use crate::osd::{Chime, Sound};
use listen::{Alert, Heard};

#[derive(Deserialize)]
struct Answer {
    id: u32,
    index: Option<u32>,
    #[serde(default)]
    field: String,
}

/// The alerts apps ask for, which Kestrel hands to the shell, and the bell
/// they ring.
pub(crate) struct Alerts {
    connection: Connection,
    queue: EventQueue<Heard>,
    heard: Heard,
    sound: Sender<Sound>,
    _shell: KestrelAlertShellV1,
    _access: KestrelAccessV1,
}

impl Alerts {
    pub(crate) fn connect(sound: Sender<Sound>) -> Result<Self, adler::Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, queue) = registry_queue_init::<Heard>(&connection)?;
        let shell = globals.bind(&queue.handle(), 1..=1, ())?;
        let access = globals.bind(&queue.handle(), 1..=1, ())?;
        connection.flush()?;
        Ok(Self {
            connection,
            queue,
            heard: Heard::default(),
            sound,
            _shell: shell,
            _access: access,
        })
    }

    fn shown(&self) -> Vec<&Alert> {
        self.heard
            .alerts
            .iter()
            .filter(|alert| alert.done)
            .collect()
    }
}

impl Feed for Alerts {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.connection.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        if let Some(guard) = self.queue.prepare_read() {
            let _ = guard.read();
        }
        let _ = self.queue.dispatch_pending(&mut self.heard);
        let _ = self.connection.flush();
        for _ in 0..std::mem::take(&mut self.heard.bells) {
            let _ = self.sound.send(Sound::Chime(Chime::Bell));
        }
        let mut updates = Vec::new();
        if std::mem::take(&mut self.heard.changed) {
            updates.push(Update {
                topic: "alerts",
                json: serde_json::to_string(&self.shown()).unwrap_or_default(),
            });
        }
        if let Some(toggled) = self.heard.toggled.take() {
            updates.push(Update {
                topic: "keyboard-access",
                json: toggled,
            });
        }
        updates
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "alertAnswer" {
            return false;
        }
        let Ok(answer) = serde_json::from_str::<Answer>(json) else {
            return false;
        };
        let Some(position) = self
            .heard
            .alerts
            .iter()
            .position(|alert| alert.id == answer.id)
        else {
            return false;
        };
        let alert = self.heard.alerts.remove(position);
        match answer.index {
            Some(index) => alert.resource.choose(index, answer.field),
            None => alert.resource.cancel(),
        }
        alert.resource.destroy();
        let _ = self.connection.flush();
        self.heard.changed = true;
        true
    }
}
