use std::collections::HashMap;
use std::ffi::CStr;
use std::os::fd::AsFd;

use kbvm::xkb::Context;
use kbvm::xkb::diagnostic::Diagnostic;
use kbvm::xkb::rmlvo::Group;
use rustix::fs::{MemfdFlags, SealFlags};
use wayland_client::protocol::wl_keyboard::KeymapFormat;
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1;

const LAYOUT: Group<'static> = Group {
    layout: "us",
    variant: "",
};
const SHIFT: u32 = 1;
const CONTROL: u32 = 4;
const ALT: u32 = 8;
const LOGO: u32 = 64;

pub(super) struct Keys {
    text: String,
    codes: HashMap<u32, u32>,
}

impl Keys {
    pub(super) fn new() -> Result<Self, adler::Error> {
        let keymap = Context::default().keymap_from_names(
            Vec::<Diagnostic>::new(),
            None,
            None,
            Some(&[LAYOUT]),
            None,
        );
        let mut codes = HashMap::new();
        for key in keymap.keys() {
            let Some(group) = key.groups().flatten().next() else {
                continue;
            };
            for level in group.levels() {
                for symbol in level.symbols() {
                    codes.entry(symbol.0).or_insert(key.keycode().to_evdev());
                }
            }
        }
        Ok(Self {
            text: keymap.format().to_string(),
            codes,
        })
    }

    pub(super) fn upload(&self, keyboard: &ZwpVirtualKeyboardV1) -> Result<(), adler::Error> {
        let name: &CStr = c"roof-keyboard-keymap";
        let file = rustix::fs::memfd_create(name, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)?;
        let mut bytes = self.text.clone().into_bytes();
        bytes.push(0);
        rustix::io::write(&file, &bytes)?;
        rustix::fs::fcntl_add_seals(
            &file,
            SealFlags::SHRINK | SealFlags::GROW | SealFlags::WRITE,
        )?;
        keyboard.keymap(KeymapFormat::XkbV1.into(), file.as_fd(), bytes.len() as u32);
        Ok(())
    }

    pub(super) fn code(&self, keyval: u32) -> Option<u32> {
        self.codes.get(&keyval).copied()
    }

    pub(super) fn mask(&self, modifiers: &[u32]) -> u32 {
        modifiers
            .iter()
            .map(|&keyval| match keyval {
                0xffe1 | 0xffe2 => SHIFT,
                0xffe3 | 0xffe4 => CONTROL,
                0xffe9 | 0xffea => ALT,
                0xffeb | 0xffec => LOGO,
                _ => 0,
            })
            .fold(0, |mask, bit| mask | bit)
    }
}
