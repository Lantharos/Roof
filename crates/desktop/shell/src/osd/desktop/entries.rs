use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULTS: &str = "[Default Applications]";
const CACHE: &str = "[MIME Cache]";
const ENTRY: &str = "[Desktop Entry]";

fn dirs(home: &str, home_fallback: &str, system: &str, system_fallback: &str) -> Vec<PathBuf> {
    let home = env::var_os(home)
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|folder| Path::new(&folder).join(home_fallback)));
    let system = env::var(system).unwrap_or_else(|_| system_fallback.into());
    home.into_iter()
        .chain(
            system
                .split(':')
                .filter(|dir| !dir.is_empty())
                .map(PathBuf::from),
        )
        .collect()
}

fn data_dirs() -> Vec<PathBuf> {
    dirs(
        "XDG_DATA_HOME",
        ".local/share",
        "XDG_DATA_DIRS",
        "/usr/local/share:/usr/share",
    )
}

fn config_dirs() -> Vec<PathBuf> {
    dirs("XDG_CONFIG_HOME", ".config", "XDG_CONFIG_DIRS", "/etc/xdg")
}

fn listed(path: &Path, section: &str, key: &str) -> Vec<String> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == section;
        } else if inside
            && let Some((name, value)) = line.split_once('=')
            && name.trim() == key
        {
            return value
                .split(';')
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(|id| id.strip_suffix(".desktop").unwrap_or(id).to_owned())
                .collect();
        }
    }
    Vec::new()
}

fn lists() -> Vec<PathBuf> {
    let desktops = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let names: Vec<String> = desktops
        .split(':')
        .filter(|desktop| !desktop.is_empty())
        .map(|desktop| format!("{}-mimeapps.list", desktop.to_lowercase()))
        .chain(["mimeapps.list".to_owned()])
        .collect();
    let config = config_dirs();
    let data: Vec<PathBuf> = data_dirs()
        .iter()
        .map(|dir| dir.join("applications"))
        .collect();
    config
        .iter()
        .chain(&data)
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .collect()
}

pub(super) fn default_for(mime: &str) -> Option<String> {
    let chosen = lists()
        .iter()
        .flat_map(|list| listed(list, DEFAULTS, mime))
        .find(|id| exists(id));
    chosen.or_else(|| {
        data_dirs()
            .iter()
            .flat_map(|dir| listed(&dir.join("applications/mimeinfo.cache"), CACHE, mime))
            .find(|id| exists(id))
    })
}

fn entry_path(id: &str) -> Option<PathBuf> {
    let file = format!("{id}.desktop");
    data_dirs().into_iter().find_map(|dir| {
        let applications = dir.join("applications");
        let flat = applications.join(&file);
        if flat.is_file() {
            return Some(flat);
        }
        let nested = applications.join(file.replacen('-', "/", 1));
        nested.is_file().then_some(nested)
    })
}

pub(super) fn exists(id: &str) -> bool {
    entry_path(id).is_some_and(|path| shown(&path))
}

fn shown_in_category(path: &Path, category: Option<&str>) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let mut inside = false;
    let mut matched_category = category.is_none();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == ENTRY;
        } else if inside && let Some((name, value)) = line.split_once('=') {
            let value = value.trim();
            match name.trim() {
                "NoDisplay" | "Hidden" if value == "true" => return false,
                "Categories" if !matched_category => {
                    if let Some(wanted) = category {
                        matched_category =
                            value.split(';').map(str::trim).any(|item| item == wanted);
                    }
                }
                _ => {}
            }
        }
    }
    matched_category
}

fn shown(path: &Path) -> bool {
    shown_in_category(path, None)
}

pub(super) fn first_in(category: &str) -> Option<String> {
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    for dir in data_dirs() {
        collect(&dir.join("applications"), "", &mut found);
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
        .into_iter()
        .find(|(_, path)| shown_in_category(path, Some(category)))
        .map(|(id, _)| id)
}

fn collect(dir: &Path, prefix: &str, found: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            collect(&path, &format!("{prefix}{name}-"), found);
        } else if let Some(stem) = name.strip_suffix(".desktop") {
            let id = format!("{prefix}{stem}");
            if !found.iter().any(|(known, _)| *known == id) {
                found.push((id, path));
            }
        }
    }
}
