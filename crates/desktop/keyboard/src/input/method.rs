use std::time::Instant;

use kestrel_protocols::input_mode::client::{
    kestrel_input_mode_manager_v1::KestrelInputModeManagerV1,
    kestrel_input_mode_v1::{self, KestrelInputModeV1},
};
use wayland_client::globals::GlobalListContents;
use wayland_client::protocol::{
    wl_keyboard::KeyState,
    wl_registry::WlRegistry,
    wl_seat::{self, Capability, WlSeat},
};
use wayland_client::{Connection, Dispatch, QueueHandle, WEnum, delegate_noop};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{self, ZwpInputMethodV2},
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

use super::keys::Keys;

const HINT_AUTO_CAPITALIZATION: u32 = 4;
const HINT_TITLECASE: u32 = 32;

fn summarize_before(text: &str) -> &'static str {
    if text.is_empty() {
        return "";
    }
    let trailing_space = text.ends_with(' ');
    let trimmed = text.trim_end();
    let sentence_end = trimmed.is_empty() || trimmed.ends_with(['.', '!', '?']);
    match (sentence_end, trailing_space) {
        (true, true) => ". ",
        (true, false) => ".",
        (false, true) => "a ",
        (false, false) => "a",
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Field {
    pub(super) active: bool,
    pub(super) hidden: bool,
    pub(super) activations: u32,
    pub(super) purpose: u32,
    pub(super) hints: u32,
    pub(super) before: &'static str,
}

pub(super) struct Method {
    method: ZwpInputMethodV2,
    keyboard: ZwpVirtualKeyboardV1,
    keys: Keys,
    started: Instant,
    dones: u32,
    pending: Field,
    field: Field,
    shown_field: Option<Field>,
    touchscreen: bool,
    touch: bool,
    keyboard_attached: bool,
    shown_touch_typing: Option<bool>,
}

impl Method {
    pub(super) fn new(
        method: ZwpInputMethodV2,
        keyboard: ZwpVirtualKeyboardV1,
        keys: Keys,
    ) -> Self {
        Self {
            method,
            keyboard,
            keys,
            started: Instant::now(),
            dones: 0,
            pending: Field::default(),
            field: Field::default(),
            shown_field: None,
            touchscreen: false,
            touch: false,
            keyboard_attached: false,
            shown_touch_typing: None,
        }
    }

    pub(super) fn take_field(&mut self) -> Option<Field> {
        (self.shown_field.as_ref() != Some(&self.field)).then(|| {
            self.shown_field = Some(self.field.clone());
            self.field.clone()
        })
    }

    pub(super) fn touch_input(&self) -> bool {
        self.touchscreen || self.touch
    }

    pub(super) fn take_touch_typing(&mut self) -> Option<bool> {
        let typing = self.touch && !self.keyboard_attached;
        (self.shown_touch_typing != Some(typing)).then(|| {
            self.shown_touch_typing = Some(typing);
            typing
        })
    }

    pub(super) fn commit(&self, text: String) {
        self.method.commit_string(text);
        self.method.commit(self.dones);
    }

    pub(super) fn press(&self, keyval: u32, pressed: bool, modifiers: &[u32]) {
        let Some(code) = self.keys.code(keyval) else {
            return;
        };
        let mask = self.keys.mask(modifiers);
        let time = self.started.elapsed().as_millis() as u32;
        if pressed && mask != 0 {
            self.keyboard.modifiers(mask, 0, 0, 0);
        }
        let state = if pressed {
            KeyState::Pressed
        } else {
            KeyState::Released
        };
        self.keyboard.key(time, code, state.into());
        if !pressed && mask != 0 {
            self.keyboard.modifiers(0, 0, 0, 0);
        }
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
                    ..Field::default()
                };
            }
            zwp_input_method_v2::Event::Deactivate => method.pending.active = false,
            zwp_input_method_v2::Event::SurroundingText { text, cursor, .. } => {
                let prefix = text.get(..cursor as usize).unwrap_or_default();
                method.pending.before = summarize_before(prefix);
            }
            zwp_input_method_v2::Event::ContentType { hint, purpose } => {
                method.pending.hints = raw(hint, |hint| hint.bits());
                method.pending.purpose = raw(purpose, u32::from);
            }
            zwp_input_method_v2::Event::Done => {
                method.dones = method.dones.wrapping_add(1);
                let mut committed = method.pending.clone();
                if committed.hints & (HINT_AUTO_CAPITALIZATION | HINT_TITLECASE) == 0 {
                    committed.before = "";
                }
                method.field = committed;
            }
            _ => {}
        }
    }
}

fn raw<T>(value: WEnum<T>, bits: impl Fn(T) -> u32) -> u32 {
    match value {
        WEnum::Value(value) => bits(value),
        WEnum::Unknown(unknown) => unknown,
    }
}

impl Dispatch<KestrelInputModeV1, ()> for Method {
    fn event(
        method: &mut Self,
        _: &KestrelInputModeV1,
        event: kestrel_input_mode_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            kestrel_input_mode_v1::Event::Touch { touch } => method.touch = touch != 0,
            kestrel_input_mode_v1::Event::Keyboard { attached } => {
                method.keyboard_attached = attached != 0;
            }
            kestrel_input_mode_v1::Event::InputPanel { visible } if method.field.active => {
                method.field.hidden = visible == 0;
                method.pending.hidden = method.field.hidden;
                if visible != 0 {
                    method.field.activations = method.field.activations.wrapping_add(1);
                    method.pending.activations = method.field.activations;
                }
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

impl Dispatch<WlSeat, ()> for Method {
    fn event(
        method: &mut Self,
        _: &WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities { capabilities } = event {
            method.touchscreen =
                raw(capabilities, |flags| flags.bits()) & Capability::Touch.bits() != 0;
        }
    }
}

delegate_noop!(Method: ZwpInputMethodManagerV2);
delegate_noop!(Method: ZwpVirtualKeyboardManagerV1);
delegate_noop!(Method: ZwpVirtualKeyboardV1);
delegate_noop!(Method: KestrelInputModeManagerV1);
