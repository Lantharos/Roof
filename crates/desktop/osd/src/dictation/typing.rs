use std::os::fd::{AsFd, BorrowedFd};

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry::WlRegistry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{self, ZwpInputMethodV2},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Field {
    pub(super) active: bool,
    pub(super) activations: u32,
}

struct Method {
    method: ZwpInputMethodV2,
    dones: u32,
    pending: Field,
    field: Field,
}

pub(super) struct Typing {
    connection: Connection,
    queue: EventQueue<Method>,
    method: Method,
    shown: Option<Field>,
}

impl Typing {
    pub(super) fn connect() -> Result<Self, adler::Error> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<Method>(&connection)?;
        let handle = queue.handle();
        let seat: WlSeat = globals.bind(&handle, 1..=9, ())?;
        let methods: ZwpInputMethodManagerV2 = globals.bind(&handle, 1..=1, ())?;
        let mut method = Method {
            method: methods.get_input_method(&seat, &handle, ()),
            dones: 0,
            pending: Field::default(),
            field: Field::default(),
        };
        queue.roundtrip(&mut method)?;
        Ok(Self {
            connection,
            queue,
            method,
            shown: None,
        })
    }

    pub(super) fn fd(&self) -> BorrowedFd<'_> {
        self.connection.as_fd()
    }

    pub(super) fn changed(&mut self) -> Option<Field> {
        if let Some(guard) = self.queue.prepare_read() {
            let _ = guard.read();
        }
        let _ = self.queue.dispatch_pending(&mut self.method);
        let field = self.method.field;
        (self.shown != Some(field)).then(|| {
            self.shown = Some(field);
            field
        })
    }

    pub(super) fn preedit(&self, text: &str) {
        let end = text.len() as i32;
        self.method
            .method
            .set_preedit_string(text.to_owned(), end, end);
        self.done();
    }

    pub(super) fn commit(&self, text: &str) {
        self.method.method.commit_string(text.to_owned());
        self.done();
    }

    pub(super) fn clear(&self) {
        self.done();
    }

    fn done(&self) {
        self.method.method.commit(self.method.dones);
        let _ = self.connection.flush();
    }
}

impl Dispatch<ZwpInputMethodV2, ()> for Method {
    fn event(
        method: &mut Self,
        _: &ZwpInputMethodV2,
        event: zwp_input_method_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwp_input_method_v2::Event::Activate => {
                method.pending = Field {
                    active: true,
                    activations: method.pending.activations.wrapping_add(1),
                };
            }
            zwp_input_method_v2::Event::Deactivate => method.pending.active = false,
            zwp_input_method_v2::Event::Done => {
                method.dones = method.dones.wrapping_add(1);
                method.field = method.pending;
            }
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Method {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Method: ignore WlSeat);
delegate_noop!(Method: ZwpInputMethodManagerV2);
