use super::{Command, Seat};
use async_io::Timer;
use kestrel_protocols::input_mode::client::{
    kestrel_input_mode_manager_v1::KestrelInputModeManagerV1,
    kestrel_input_mode_v1::{self, KestrelInputModeV1},
};
use serde_json::json;
use std::time::Duration;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{self, ZwpInputMethodV2},
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

impl Seat {
    pub(super) fn insert(&mut self, handle: &QueueHandle<Self>) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        self.deadline = None;
        if self.active
            && let Some(text) = pending.text
        {
            self.method.commit_string(text);
            self.method.commit(self.serial);
            return;
        }
        if pending.text.is_some() {
            self.replace(pending.contents, handle);
            let tx = self.tx.clone();
            let generation = self.selection;
            self.restoring = Some(self.exec.spawn(async move {
                Timer::after(Duration::from_millis(500)).await;
                let _ = tx.send(Command::Restore { generation }).await;
            }));
        } else {
            self.files(None);
            self.offer(pending.contents, handle);
        }
        let keyboard = self
            .keyboards
            .create_virtual_keyboard(&self.seat, handle, ());
        if let Err(error) = crate::paste::press_paste(&keyboard, pending.terminal) {
            eprintln!("roof: cannot paste: {error}");
        }
        keyboard.destroy();
    }
}

impl Dispatch<KestrelInputModeV1, ()> for Seat {
    fn event(
        state: &mut Self,
        _: &KestrelInputModeV1,
        event: kestrel_input_mode_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let kestrel_input_mode_v1::Event::Spot {
            output,
            x,
            y,
            width,
            height,
            centered,
        } = event
        {
            state.request += 1;
            state.out.publish("picker-spot",json!({"picker":state.locating,"request":state.request,"output":output,"x":x,"y":y,"width":width,"height":height,"centered":centered!=0}).to_string());
        }
    }
}

impl Dispatch<ZwpInputMethodV2, ()> for Seat {
    fn event(
        state: &mut Self,
        _: &ZwpInputMethodV2,
        event: zwp_input_method_v2::Event,
        _: &(),
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        match event {
            zwp_input_method_v2::Event::Activate => state.active = true,
            zwp_input_method_v2::Event::Deactivate => state.active = false,
            zwp_input_method_v2::Event::Done => {
                state.serial = state.serial.wrapping_add(1);
                if state.active && state.pending.is_some() {
                    state.insert(handle);
                }
            }
            _ => {}
        }
    }
}

delegate_noop!(Seat: KestrelInputModeManagerV1);
delegate_noop!(Seat: ZwpInputMethodManagerV2);
delegate_noop!(Seat: ZwpVirtualKeyboardManagerV1);
delegate_noop!(Seat: ZwpVirtualKeyboardV1);
