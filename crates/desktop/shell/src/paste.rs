use kbvm::xkb::Context;
use kbvm::xkb::diagnostic::Diagnostic;
use kbvm::xkb::rmlvo::Group;
use rustix::fs::{MemfdFlags, SealFlags};
use std::ffi::CStr;
use std::os::fd::AsFd;
use wayland_client::protocol::wl_keyboard::{KeyState, KeymapFormat};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1;
const KEY_LEFTCTRL: u32 = 29;
const KEY_V: u32 = 47;
const CONTROL: u32 = 4;
const KEY_LEFTSHIFT: u32 = 42;
const SHIFT: u32 = 1;

pub(crate) fn press_paste(
    keyboard: &ZwpVirtualKeyboardV1,
    terminal: bool,
) -> Result<(), adler::Error> {
    let keymap = Context::default().keymap_from_names(
        Vec::<Diagnostic>::new(),
        None,
        None,
        Some(&[Group {
            layout: "us",
            variant: "",
        }]),
        None,
    );
    let name: &CStr = c"roof-paste-keymap";
    let file = rustix::fs::memfd_create(name, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)?;
    let mut text = keymap.format().to_string().into_bytes();
    text.push(0);
    rustix::io::write(&file, &text)?;
    rustix::fs::fcntl_add_seals(
        &file,
        SealFlags::SHRINK | SealFlags::GROW | SealFlags::WRITE,
    )?;
    keyboard.keymap(KeymapFormat::XkbV1.into(), file.as_fd(), text.len() as u32);
    keyboard.key(0, KEY_LEFTCTRL, KeyState::Pressed.into());
    keyboard.modifiers(CONTROL, 0, 0, 0);
    if terminal {
        keyboard.key(0, KEY_LEFTSHIFT, KeyState::Pressed.into());
        keyboard.modifiers(CONTROL | SHIFT, 0, 0, 0);
    }
    keyboard.key(0, KEY_V, KeyState::Pressed.into());
    keyboard.key(0, KEY_V, KeyState::Released.into());
    if terminal {
        keyboard.key(0, KEY_LEFTSHIFT, KeyState::Released.into());
        keyboard.modifiers(CONTROL, 0, 0, 0);
    }
    keyboard.key(0, KEY_LEFTCTRL, KeyState::Released.into());
    keyboard.modifiers(0, 0, 0, 0);
    Ok(())
}
