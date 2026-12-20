mod accessibility;
mod apps;
mod capture;
mod desk;
mod eis;
mod input;
mod keys;
mod wayland;
mod windows;

pub(crate) use capture::{Subject, capture};
pub(crate) use desk::{Desk, Window};
pub(crate) use input::{Action, Input};
pub(crate) use keys::{parse_combo, text_keys};
pub(crate) use windows::{Described, Windows};
