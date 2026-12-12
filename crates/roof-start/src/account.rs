use std::ffi::CStr;
use std::os::fd::BorrowedFd;
use std::path::Path;

use adler::{Feed, Update};
use serde_json::json;

const ICONS: &str = "/var/lib/AccountsService/icons";
const BUFFER: usize = 4096;

pub(crate) struct Account;

impl Feed for Account {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        let Some((user, name)) = current_user() else {
            return Vec::new();
        };
        let icon = Path::new(ICONS).join(&user);
        let json = json!({
            "name": if name.is_empty() { user.clone() } else { name },
            "icon": icon.is_file().then(|| icon.to_string_lossy().into_owned()),
        });
        vec![Update {
            topic: "account",
            json: json.to_string(),
        }]
    }
}

fn current_user() -> Option<(String, String)> {
    let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
    let mut buffer = vec![0 as libc::c_char; BUFFER];
    let mut found = std::ptr::null_mut();
    let status = unsafe {
        libc::getpwuid_r(
            libc::getuid(),
            &mut entry,
            buffer.as_mut_ptr(),
            buffer.len(),
            &mut found,
        )
    };
    if status != 0 || found.is_null() {
        return None;
    }
    let text = |pointer: *const libc::c_char| unsafe { CStr::from_ptr(pointer) }.to_string_lossy();
    let user = text(entry.pw_name).into_owned();
    let name = text(entry.pw_gecos)
        .split(',')
        .next()
        .unwrap_or_default()
        .to_owned();
    Some((user, name))
}
