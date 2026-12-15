mod keys;
mod method;

use std::os::fd::{AsFd, BorrowedFd};

use adler::{Feed, Update};
use kestrel_protocols::input_mode::client::kestrel_input_mode_manager_v1::KestrelInputModeManagerV1;
use serde::Deserialize;
use serde_json::json;
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::{Connection, EventQueue};
use wayland_protocols_misc::zwp_input_method_v2::client::zwp_input_method_manager_v2::ZwpInputMethodManagerV2;
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1;

use crate::layouts;
use keys::Keys;
use method::Method;

pub struct KeyboardFeed {
    connection: Connection,
    queue: EventQueue<Method>,
    method: Method,
    replies: Vec<Update>,
}

#[derive(Deserialize)]
struct Layout {
    group: String,
    purpose: String,
}

#[derive(Deserialize)]
struct Press {
    keyval: u32,
    pressed: bool,
    #[serde(default)]
    modifiers: Vec<u32>,
}

impl KeyboardFeed {
    pub fn connect() -> Result<Self, adler::Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<Method>(&connection)?;
        let handle = queue.handle();
        let seat: WlSeat = globals.bind(&handle, 1..=9, ())?;
        let methods: ZwpInputMethodManagerV2 = globals.bind(&handle, 1..=1, ())?;
        let keyboards: ZwpVirtualKeyboardManagerV1 = globals.bind(&handle, 1..=1, ())?;
        let modes: KestrelInputModeManagerV1 = globals.bind(&handle, 1..=1, ())?;
        let keys = Keys::new()?;
        let keyboard = keyboards.create_virtual_keyboard(&seat, &handle, ());
        keys.upload(&keyboard)?;
        let mut method = Method::new(methods.get_input_method(&seat, &handle, ()), keyboard, keys);
        modes.get_input_mode(&handle, ());
        queue.roundtrip(&mut method)?;
        Ok(Self {
            connection,
            queue,
            method,
            replies: Vec::new(),
        })
    }

    fn dispatch(&mut self) {
        if let Some(guard) = self.queue.prepare_read() {
            let _ = guard.read();
        }
        let _ = self.queue.dispatch_pending(&mut self.method);
    }
}

impl Feed for KeyboardFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.connection.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.dispatch();
        let mut updates = std::mem::take(&mut self.replies);
        if let Some(field) = self.method.take_field() {
            updates.push(Update {
                topic: "field",
                json: json!({
                    "active": field.active,
                    "activations": field.activations,
                    "purpose": field.purpose,
                    "hints": field.hints,
                    "before": field.before,
                    "unavailable": self.method.unavailable,
                })
                .to_string(),
            });
        }
        if let Some(touch) = self.method.take_touch() {
            updates.push(Update {
                topic: "touch",
                json: touch.to_string(),
            });
        }
        updates
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        match topic {
            "layout" => {
                let Ok(layout) = serde_json::from_str::<Layout>(json) else {
                    return false;
                };
                self.replies.push(Update {
                    topic: "levels",
                    json: layouts::levels(&layout.group, &layout.purpose).to_owned(),
                });
            }
            "emoji" => self.replies.push(Update {
                topic: "emoji",
                json: layouts::emoji().to_owned(),
            }),
            "commit" => {
                let Ok(text) = serde_json::from_str::<String>(json) else {
                    return false;
                };
                self.method.commit(text);
            }
            "key" => {
                let Ok(press) = serde_json::from_str::<Press>(json) else {
                    return false;
                };
                self.method
                    .press(press.keyval, press.pressed, &press.modifiers);
            }
            _ => return false,
        }
        let _ = self.connection.flush();
        !self.replies.is_empty()
    }
}
