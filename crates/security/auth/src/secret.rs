use std::sync::atomic::{Ordering, compiler_fence};

use rustix::process::{Resource, Rlimit, setrlimit};

/// Keeps a crash of this program from saving what is typed into it. For a
/// program that asks for passwords or recovery keys, before it does anything else.
pub fn never_dump() {
    let none = Rlimit {
        current: Some(0),
        maximum: Some(0),
    };
    setrlimit(Resource::Core, none).expect("a limit can always be lowered");
}

pub fn forget(secret: &mut [u8]) {
    for byte in secret.iter_mut() {
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

pub(crate) struct Secret(Vec<u8>);

impl Secret {
    pub(crate) fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub(crate) fn into_bytes(mut self) -> Vec<u8> {
        std::mem::take(&mut self.0)
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        forget(&mut self.0);
    }
}
