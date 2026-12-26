use super::{Insertion, Seat};
use crate::paste::press_paste;
use kestrel_protocols::input_mode::client::{
    kestrel_input_mode_manager_v1::KestrelInputModeManagerV1,
    kestrel_input_mode_v1::{self, KestrelInputModeV1},
};
use serde_json::json;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{self, ZwpInputMethodV2},
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

const LONGEST_MESSAGE: usize = 4000;

impl Seat {
    pub(super) fn insert(&mut self, handle: &QueueHandle<Self>) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        self.deadline = None;
        match pending {
            Insertion::Text(text) => {
                let mut remaining = text.as_str();
                while !remaining.is_empty() {
                    let (chunk, rest) =
                        remaining.split_at(remaining.floor_char_boundary(LONGEST_MESSAGE));
                    self.mode.insert_text(chunk.to_owned());
                    remaining = rest;
                }
            }
            Insertion::Paste { contents, terminal } => {
                self.files(None);
                self.offer(contents, handle);
                if let Err(error) = press_paste(&self.keyboard, terminal) {
                    eprintln!("roof: cannot paste: {error}");
                }
            }
        }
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
            zwp_input_method_v2::Event::Done if state.active => state.insert(handle),
            _ => {}
        }
    }
}

delegate_noop!(Seat: KestrelInputModeManagerV1);
delegate_noop!(Seat: ZwpInputMethodManagerV2);
delegate_noop!(Seat: ZwpVirtualKeyboardManagerV1);
delegate_noop!(Seat: ZwpVirtualKeyboardV1);
