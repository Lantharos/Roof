use std::fs::File;
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;

use i18n::t;
use reis::event::Keymap;
use xkbcommon::xkb::{self, Keysym};

use crate::L10N;
use crate::errors::{Answer, TandemError};

const EVDEV_OFFSET: u32 = 8;
const SHIFTED: u32 = 1;

const MODIFIERS: [(&str, Keysym); 5] = [
    ("ctrl", Keysym::Control_L),
    ("control", Keysym::Control_L),
    ("shift", Keysym::Shift_L),
    ("alt", Keysym::Alt_L),
    ("super", Keysym::Super_L),
];

const NAMES: [(&str, &str); 22] = [
    ("enter", "Return"),
    ("return", "Return"),
    ("esc", "Escape"),
    ("escape", "Escape"),
    ("tab", "Tab"),
    ("space", "space"),
    ("backspace", "BackSpace"),
    ("delete", "Delete"),
    ("del", "Delete"),
    ("insert", "Insert"),
    ("home", "Home"),
    ("end", "End"),
    ("pageup", "Page_Up"),
    ("pagedown", "Page_Down"),
    ("up", "Up"),
    ("down", "Down"),
    ("left", "Left"),
    ("right", "Right"),
    ("menu", "Menu"),
    ("printscreen", "Print"),
    ("capslock", "Caps_Lock"),
    ("numlock", "Num_Lock"),
];

pub(crate) struct Combo {
    pub(crate) modifiers: Vec<Keysym>,
    pub(crate) keys: Vec<Keysym>,
}

fn keysym(name: &str) -> Option<Keysym> {
    let lower = name.to_lowercase();
    if let Some((_, named)) = NAMES.iter().find(|(alias, _)| *alias == lower) {
        return Some(xkb::keysym_from_name(named, xkb::KEYSYM_NO_FLAGS));
    }
    let mut characters = name.chars();
    if let (Some(character), None) = (characters.next(), characters.next()) {
        return Some(xkb::utf32_to_keysym(u32::from(character)));
    }
    Some(xkb::keysym_from_name(name, xkb::KEYSYM_CASE_INSENSITIVE)).filter(|found| found.raw() != 0)
}

fn unknown_key(key: &str) -> TandemError {
    TandemError::InvalidArgs(t!(L10N, "tandem-error-unknown-key", key = key))
}

pub(crate) fn parse_combo(combo: &str) -> Answer<Combo> {
    if combo.is_empty() {
        return Err(unknown_key(combo));
    }
    let parts = split_combo(combo);
    let mut parsed = Combo {
        modifiers: Vec::new(),
        keys: Vec::new(),
    };
    for (index, part) in parts.iter().enumerate() {
        let modifier = MODIFIERS
            .iter()
            .find(|(name, _)| part.eq_ignore_ascii_case(name))
            .map(|(_, keysym)| *keysym);
        if let Some(modifier) = modifier.filter(|_| parsed.keys.is_empty()) {
            parsed.modifiers.push(modifier);
            continue;
        }
        if let Some(key) = keysym(part) {
            parsed.keys.push(key);
            continue;
        }
        if parsed.keys.is_empty() && index < parts.len() - 1 {
            return Err(TandemError::InvalidArgs(t!(
                L10N,
                "tandem-error-unknown-modifier",
                modifier = *part
            )));
        }
        return Err(unknown_key(part));
    }
    Ok(parsed)
}

fn split_combo(combo: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (index, character) in combo.char_indices() {
        if character == '+' && index > start && index + 1 < combo.len() {
            parts.push(&combo[start..index]);
            start = index + 1;
        }
    }
    parts.push(&combo[start..]);
    parts
}

pub(crate) fn text_keys(text: &str) -> Vec<Keysym> {
    text.chars()
        .map(|character| match character {
            '\n' => Keysym::Return,
            '\t' => Keysym::Tab,
            character => xkb::utf32_to_keysym(u32::from(character)),
        })
        .collect()
}

#[derive(Clone, Copy)]
pub(crate) struct Press {
    pub(crate) key: u32,
    pub(crate) shift: Option<u32>,
}

/// Finds the keys that type each keysym in the keymap Kestrel sends.
pub(crate) struct Keys {
    keymap: xkb::Keymap,
    shift: Option<u32>,
}

impl Keys {
    pub(crate) fn read(keymap: &Keymap) -> Option<Self> {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let file = File::from(keymap.fd.as_fd().try_clone_to_owned().ok()?);
        let mut text = vec![0; keymap.size as usize];
        file.read_exact_at(&mut text, 0).ok()?;
        let text = String::from_utf8(text).ok()?;
        let keymap = xkb::Keymap::new_from_string(
            &context,
            text.trim_end_matches('\0').to_owned(),
            xkb::KEYMAP_FORMAT_TEXT_V1,
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        )?;
        let mut keys = Self {
            keymap,
            shift: None,
        };
        keys.shift = keys.find(Keysym::Shift_L).map(|(key, _)| key);
        Some(keys)
    }

    pub(crate) fn press(&self, keysym: Keysym) -> Answer<Press> {
        let missing = || unknown_key(&xkb::keysym_get_name(keysym));
        let (key, level) = self.find(keysym).ok_or_else(missing)?;
        let shift = match level {
            0 => None,
            _ => Some(self.shift.ok_or_else(missing)?),
        };
        Ok(Press { key, shift })
    }

    fn find(&self, wanted: Keysym) -> Option<(u32, u32)> {
        let first = self.keymap.min_keycode().raw();
        let last = self.keymap.max_keycode().raw();
        (0..=SHIFTED).find_map(|level| {
            (first..=last).find_map(|code| {
                self.keymap
                    .key_get_syms_by_level(xkb::Keycode::new(code), 0, level)
                    .contains(&wanted)
                    .then(|| (code - EVDEV_OFFSET, level))
            })
        })
    }
}
