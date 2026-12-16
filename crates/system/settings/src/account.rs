use std::ffi::{CStr, CString};
use std::os::fd::BorrowedFd;
use std::path::{Path, PathBuf};

use adler::{Feed, Update};
use serde_json::json;

const ICONS: &str = "/var/lib/AccountsService/icons";
const BUFFER: usize = 4096;

pub struct Person {
    pub user: String,
    pub name: String,
    pub icon: Option<PathBuf>,
}

impl Person {
    pub fn current() -> Option<Self> {
        Self::with_uid(unsafe { libc::getuid() })
    }

    pub fn with_uid(uid: u32) -> Option<Self> {
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut buffer = vec![0 as libc::c_char; BUFFER];
        let mut found = std::ptr::null_mut();
        let status = unsafe {
            libc::getpwuid_r(
                uid,
                &mut entry,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            )
        };
        (status == 0 && !found.is_null()).then(|| Self::from_entry(&entry))
    }

    pub fn named(user: &str) -> Option<Self> {
        let user = CString::new(user).ok()?;
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut buffer = vec![0 as libc::c_char; BUFFER];
        let mut found = std::ptr::null_mut();
        let status = unsafe {
            libc::getpwnam_r(
                user.as_ptr(),
                &mut entry,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            )
        };
        (status == 0 && !found.is_null()).then(|| Self::from_entry(&entry))
    }

    fn from_entry(entry: &libc::passwd) -> Self {
        let text =
            |pointer: *const libc::c_char| unsafe { CStr::from_ptr(pointer) }.to_string_lossy();
        let user = text(entry.pw_name).into_owned();
        let name = text(entry.pw_gecos)
            .split(',')
            .next()
            .unwrap_or_default()
            .to_owned();
        let icon = Path::new(ICONS).join(&user);
        Self {
            name: if name.is_empty() { user.clone() } else { name },
            icon: icon.is_file().then_some(icon),
            user,
        }
    }
}

pub struct Account;

impl Feed for Account {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        let Some(person) = Person::current() else {
            return Vec::new();
        };
        let json = json!({
            "user": person.user,
            "name": person.name,
            "icon": person.icon.map(|icon| icon.to_string_lossy().into_owned()),
        });
        vec![Update {
            topic: "account",
            json: json.to_string(),
        }]
    }
}
