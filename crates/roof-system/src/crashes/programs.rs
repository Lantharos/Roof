use std::env;
use std::fs;
use std::path::PathBuf;

use roof_i18n::t;

const SHELL: &str = "kestrel";
const ROOF: &str = "roof";
const LUFT_APP: &str = "com.lantharos.";
const DESKTOP_ENTRY: &str = ".desktop";

const PARTS: [(&str, &str); 16] = [
    ("kestrel-post", "crash-reports-name-post"),
    ("kestrel-search", "crash-reports-name-search"),
    ("kestrel-settings", "crash-reports-name-desktop-settings"),
    ("kestrel-watchdog", "crash-reports-name-watchdog"),
    ("luft-accounts", "crash-reports-name-accounts"),
    ("shield", "crash-reports-name-firewall"),
    ("luft-handwriting", "crash-reports-name-handwriting"),
    ("luft-keyring", "crash-reports-name-keyring"),
    ("printers", "crash-reports-name-printers"),
    ("remoted", "crash-reports-name-remote-login"),
    ("luft-speech", "crash-reports-name-dictation"),
    ("luft-thumbnailer", "crash-reports-name-thumbnails"),
    ("updater", "crash-reports-name-updates"),
    ("portguard", "crash-reports-name-usb-protection"),
    ("peek", "crash-reports-name-peek"),
    ("trustd", "crash-reports-name-encryption"),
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
        return t!(crate::L10N, "crash-reports-title-desktop");
    }
    let part = || {
        PARTS
            .iter()
            .find(|(name, _)| *name == program)
            .map(|(_, part)| crate::L10N.t(part))
    };
    match luft_app(program).or_else(part) {
        Some(app) => t!(crate::L10N, "crash-reports-title-app", app = app),
        None => t!(crate::L10N, "crash-reports-title-part"),
    }
}
