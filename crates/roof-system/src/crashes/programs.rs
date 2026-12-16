use std::env;
use std::fs;
use std::path::PathBuf;

const SHELL: &str = "kestrel";
const ROOF: &str = "roof";
const LUFT_APP: &str = "com.lantharos.";
const DESKTOP_ENTRY: &str = ".desktop";

const PARTS: [(&str, &str); 16] = [
    ("kestrel-post", "Post"),
    ("kestrel-search", "Search"),
    ("kestrel-settings", "The desktop’s settings service"),
    ("kestrel-watchdog", "The graphics watchdog"),
    ("luft-accounts", "Online accounts"),
    ("shield", "The firewall"),
    ("luft-handwriting", "Handwriting recognition"),
    ("luft-keyring", "Luft Keyring"),
    ("printers", "Printing"),
    ("remoted", "Remote login"),
    ("luft-speech", "Dictation"),
    ("luft-thumbnailer", "Thumbnails"),
    ("updater", "Updates"),
    ("portguard", "USB protection"),
    ("peek", "Peek"),
    ("trustd", "Device encryption"),
];

fn is_desktop(program: &str) -> bool {
    program == SHELL || program == ROOF || program.starts_with("roof-")
}

fn application_folders() -> Vec<PathBuf> {
    let home = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    let shared = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    home.into_iter()
        .chain(
            shared
                .split(':')
                .filter(|dir| !dir.is_empty())
                .map(PathBuf::from),
        )
        .map(|dir| dir.join("applications"))
        .collect()
}

fn built_app(program: &str) -> Option<String> {
    env::var_os("KESTREL_LUFT_APPS")?;
    application_folders().into_iter().find_map(|folder| {
        fs::read_dir(folder).ok()?.flatten().find_map(|entry| {
            let file = entry.file_name().into_string().ok()?;
            let id = file.strip_suffix(DESKTOP_ENTRY)?;
            let named = id.strip_prefix(LUFT_APP)?;
            (named.to_lowercase() == program).then(|| id.to_owned())
        })
    })
}

fn luft_app(program: &str) -> Option<String> {
    let id = if program.starts_with(LUFT_APP) {
        program.to_owned()
    } else {
        built_app(program)?
    };
    adler::find_app(&id).map(|found| found.name)
}

pub(crate) fn closed_title(program: &str) -> String {
    if is_desktop(program) {
        return "The desktop closed unexpectedly".into();
    }
    let part = || {
        PARTS
            .iter()
            .find(|(name, _)| *name == program)
            .map(|(_, part)| (*part).to_owned())
    };
    match luft_app(program).or_else(part) {
        Some(name) => format!("{name} closed unexpectedly"),
        None => "A part of Luft closed unexpectedly".into(),
    }
}
