use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use roof_settings::Snapshot;

const THEME: &str = "/org/gnome/desktop/sound/theme-name";
const CUSTOM: &str = "/com/lantharos/kestrel/sounds/custom";
const DEFAULT_THEME: &str = "luft";
const FALLBACK_THEME: &str = "freedesktop";
const DEEPEST: usize = 8;
const EXTENSIONS: [&str; 4] = [".disabled", ".oga", ".ogg", ".wav"];

pub(super) fn lookup(settings: &Snapshot, name: &str) -> Option<PathBuf> {
    if let Some((_, path)) = settings
        .pairs(CUSTOM)
        .into_iter()
        .find(|(sound, _)| sound == name)
    {
        return Some(PathBuf::from(path));
    }
    let theme = settings.text(THEME).unwrap_or_else(|| DEFAULT_THEME.into());
    let mut folders = Vec::new();
    let mut seen = Vec::new();
    add_theme(&theme, 0, &mut folders, &mut seen);
    add_theme(FALLBACK_THEME, 0, &mut folders, &mut seen);
    let mut candidate = name;
    loop {
        if let Some(found) = find(&folders, candidate) {
            return found;
        }
        candidate = &candidate[..candidate.rfind('-')?];
    }
}

fn find(folders: &[PathBuf], name: &str) -> Option<Option<PathBuf>> {
    folders.iter().find_map(|folder| {
        EXTENSIONS
            .iter()
            .enumerate()
            .find_map(|(index, extension)| {
                let path = folder.join(format!("{name}{extension}"));
                path.is_file().then(|| (index > 0).then_some(path))
            })
    })
}

fn add_theme(name: &str, depth: usize, folders: &mut Vec<PathBuf>, seen: &mut Vec<String>) {
    if depth > DEEPEST || seen.iter().any(|known| known == name) {
        return;
    }
    seen.push(name.to_owned());
    let mut inherits = None;
    for dir in data_dirs() {
        let root = dir.join("sounds").join(name);
        let Ok(index) = fs::read_to_string(root.join("index.theme")) else {
            continue;
        };
        let theme = Index::parse(&index);
        folders.extend(
            theme
                .directories
                .iter()
                .filter(|folder| theme.stereo(folder))
                .map(|folder| root.join(folder)),
        );
        inherits.get_or_insert(theme.inherits);
    }
    for parent in inherits.unwrap_or_default() {
        add_theme(&parent, depth + 1, folders, seen);
    }
}

struct Index<'a> {
    text: &'a str,
    directories: Vec<String>,
    inherits: Vec<String>,
}

impl<'a> Index<'a> {
    fn parse(text: &'a str) -> Self {
        let list = |key| {
            value(text, "Sound Theme", key)
                .map(|value| {
                    value
                        .split([',', ';'])
                        .map(str::trim)
                        .filter(|item| !item.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        Self {
            text,
            directories: list("Directories"),
            inherits: list("Inherits"),
        }
    }

    fn stereo(&self, folder: &str) -> bool {
        value(self.text, folder, "OutputProfile").is_none_or(|profile| profile == "stereo")
    }
}

fn value<'a>(text: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|line| line.strip_suffix(']'))
        {
            inside = name == section;
        } else if inside
            && let Some((name, value)) = line.split_once('=')
            && name.trim() == key
        {
            return Some(value.trim());
        }
    }
    None
}

fn data_dirs() -> Vec<PathBuf> {
    let home = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".local/share")));
    let system = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    home.into_iter()
        .chain(
            system
                .split(':')
                .filter(|dir| !dir.is_empty())
                .map(PathBuf::from),
        )
        .collect()
}
