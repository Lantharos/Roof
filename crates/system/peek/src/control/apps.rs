use std::env;
use std::fs;
use std::path::PathBuf;

const SYSTEM_DATA: &str = "/usr/local/share:/usr/share";
const ENTRY: &str = "[Desktop Entry]";

fn data_folders() -> impl Iterator<Item = PathBuf> {
    let home = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".local/share")));
    let system = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| SYSTEM_DATA.into());
    home.into_iter()
        .chain(system.split(':').map(PathBuf::from).collect::<Vec<_>>())
}

/// The name an app's desktop entry gives it, or nothing when it has none.
pub(crate) fn name(app_id: &str) -> String {
    if app_id.is_empty() || app_id.contains('/') {
        return String::new();
    }
    data_folders()
        .find_map(|folder| {
            fs::read_to_string(folder.join(format!("applications/{app_id}.desktop"))).ok()
        })
        .and_then(|entry| {
            entry
                .lines()
                .skip_while(|line| line.trim() != ENTRY)
                .skip(1)
                .take_while(|line| !line.starts_with('['))
                .find_map(|line| line.strip_prefix("Name="))
                .map(str::to_owned)
        })
        .unwrap_or_default()
}
