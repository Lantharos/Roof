use std::ffi::{CStr, CString};
use std::path::{Path, PathBuf};

const ICONS: &str = "/var/lib/AccountsService/icons";
const BUFFER: usize = 4096;

pub struct Person {
    pub uid: u32,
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
        let text = |pointer: *const libc::c_char| {
            if pointer.is_null() {
                std::borrow::Cow::Borrowed("")
            } else {
                unsafe { CStr::from_ptr(pointer) }.to_string_lossy()
            }
        };
        let user = text(entry.pw_name).into_owned();
        let name = text(entry.pw_gecos)
            .split(',')
            .next()
            .unwrap_or_default()
            .to_owned();
        let icon = Path::new(ICONS).join(&user);
        Self {
            uid: entry.pw_uid,
            name: if name.is_empty() { user.clone() } else { name },
            icon: icon.is_file().then_some(icon),
            user,
        }
    }
}
