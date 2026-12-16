mod index;

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use index::{Index, Subdir};

use super::data_home;
use super::names::shipped_glyph;

const FALLBACK_THEMES: [&str; 3] = ["Adwaita", "gnome", "hicolor"];
const SHIPPED_SUBDIR: &str = "scalable/apps";
const CACHE: &str = "icon-theme.cache";

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Suffix {
    Xpm = 1,
    Svg = 2,
    Png = 4,
    SymbolicPng = 8,
}

impl Suffix {
    fn of(file: &str) -> Option<Self> {
        if file.ends_with(".symbolic.png") {
            Some(Self::SymbolicPng)
        } else if file.ends_with(".png") {
            Some(Self::Png)
        } else if file.ends_with(".svg") {
            Some(Self::Svg)
        } else if file.ends_with(".xpm") {
            Some(Self::Xpm)
        } else {
            None
        }
    }

    fn best(flags: u8) -> Option<Self> {
        [Self::SymbolicPng, Self::Png, Self::Svg, Self::Xpm]
            .into_iter()
            .find(|suffix| flags & *suffix as u8 != 0)
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Xpm => ".xpm",
            Self::Svg => ".svg",
            Self::Png => ".png",
            Self::SymbolicPng => ".symbolic.png",
        }
    }
}

fn stem(file: &str) -> &str {
    file.strip_suffix(".symbolic.png")
        .or_else(|| file.rsplit_once('.').map(|(stem, _)| stem))
        .unwrap_or(file)
}

pub(super) enum Found {
    File(PathBuf),
    Shipped(String),
}

enum Place {
    Folder(PathBuf, OnceCell<HashMap<String, u8>>),
    Shipped,
}

impl Place {
    fn flags(&self, name: &str) -> u8 {
        match self {
            Self::Folder(path, icons) => icons
                .get_or_init(|| listing(path))
                .get(name)
                .copied()
                .unwrap_or(0),
            Self::Shipped => shipped_glyph(name).map_or(0, |_| Suffix::Svg as u8),
        }
    }
}

fn listing(path: &Path) -> HashMap<String, u8> {
    let mut icons = HashMap::new();
    for file in fs::read_dir(path).into_iter().flatten().flatten() {
        let Some(file) = file.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if let Some(suffix) = Suffix::of(&file) {
            *icons.entry(stem(&file).to_owned()).or_insert(0) |= suffix as u8;
        }
    }
    icons
}

struct Dir {
    subdir: Subdir,
    place: Place,
}

struct Theme {
    dirs: Vec<Dir>,
}

impl Theme {
    fn lookup(&self, name: &str, size: i32) -> Option<Found> {
        let mut best: Option<(&Dir, i32, Suffix)> = None;
        for dir in &self.dirs {
            let Some(suffix) = Suffix::best(dir.place.flags(name)) else {
                continue;
            };
            let difference = dir.subdir.difference(size);
            if best.is_none_or(|(current, current_difference, _)| {
                dir.subdir
                    .beats(difference, &current.subdir, current_difference, size)
            }) {
                best = Some((dir, difference, suffix));
            }
        }
        let (dir, _, suffix) = best?;
        Some(match &dir.place {
            Place::Folder(path, _) => {
                Found::File(path.join(format!("{name}{}", suffix.extension())))
            }
            Place::Shipped => Found::Shipped(name.to_owned()),
        })
    }
}

#[derive(Default)]
struct Unthemed {
    svg: Option<PathBuf>,
    other: Option<(PathBuf, Suffix)>,
}

pub(super) struct IconTheme {
    search_path: Vec<PathBuf>,
    roots: Vec<PathBuf>,
    themes: Vec<Theme>,
    inserted: HashSet<String>,
    unthemed: OnceCell<HashMap<String, Unthemed>>,
}

impl IconTheme {
    pub(super) fn load(current: &str) -> Self {
        let mut theme = Self {
            search_path: search_path(),
            roots: Vec::new(),
            themes: Vec::new(),
            inserted: HashSet::new(),
            unthemed: OnceCell::new(),
        };
        for name in [current].into_iter().chain(FALLBACK_THEMES) {
            theme.insert(name);
        }
        theme
    }

    fn insert(&mut self, name: &str) {
        if !self.inserted.insert(name.to_owned()) {
            return;
        }
        for folder in &self.search_path {
            let root = folder.join(name);
            if root.is_dir() {
                self.roots.insert(0, root);
            }
        }
        let Some(index) = self
            .search_path
            .iter()
            .find_map(|folder| Index::read(&folder.join(name).join("index.theme")))
        else {
            return;
        };
        let directories = index.list("Directories");
        if directories.is_empty() {
            return;
        }
        let mut dirs = Vec::new();
        for subdir_name in directories
            .into_iter()
            .chain(index.list("ScaledDirectories"))
        {
            let Some(subdir) = index.subdir(&subdir_name) else {
                continue;
            };
            for root in &self.roots {
                let path = root.join(&subdir_name);
                if path.is_dir() {
                    dirs.push(Dir {
                        subdir,
                        place: Place::Folder(path, OnceCell::new()),
                    });
                }
            }
            if name == "hicolor" && subdir_name == SHIPPED_SUBDIR {
                dirs.push(Dir {
                    subdir,
                    place: Place::Shipped,
                });
            }
        }
        self.themes.push(Theme { dirs });
        for parent in index.list("Inherits") {
            self.insert(&parent);
        }
    }

    pub(super) fn choose(&self, names: &[String], size: i32) -> Option<Found> {
        names
            .iter()
            .find_map(|name| {
                self.themes
                    .iter()
                    .find_map(|theme| theme.lookup(name, size))
            })
            .or_else(|| self.unthemed(names))
    }

    fn unthemed(&self, names: &[String]) -> Option<Found> {
        let icons = self
            .unthemed
            .get_or_init(|| unthemed_icons(&self.search_path));
        let icon = names.iter().find_map(|name| icons.get(name))?;
        let svg_wins = icon
            .other
            .as_ref()
            .is_none_or(|(_, suffix)| *suffix < Suffix::Png);
        match (&icon.svg, &icon.other) {
            (Some(svg), _) if svg_wins => Some(Found::File(svg.clone())),
            (_, Some((other, _))) => Some(Found::File(other.clone())),
            _ => None,
        }
    }
}

fn unthemed_icons(search_path: &[PathBuf]) -> HashMap<String, Unthemed> {
    let mut icons: HashMap<String, Unthemed> = HashMap::new();
    for folder in search_path
        .iter()
        .filter(|folder| !folder.join(CACHE).exists())
    {
        for file in fs::read_dir(folder).into_iter().flatten().flatten() {
            let Some(name) = file.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let Some(suffix) = Suffix::of(&name) else {
                continue;
            };
            let icon = icons.entry(stem(&name).to_owned()).or_default();
            if suffix == Suffix::Svg {
                icon.svg.get_or_insert(file.path());
            } else if icon.other.as_ref().is_none_or(|(_, old)| suffix > *old) {
                icon.other = Some((file.path(), suffix));
            }
        }
    }
    icons
}

fn search_path() -> Vec<PathBuf> {
    let home = env::var_os("HOME").map(PathBuf::from);
    let system: Vec<PathBuf> = env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|folders| !folders.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned())
        .split(':')
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .collect();
    data_home()
        .map(|folder| folder.join("icons"))
        .into_iter()
        .chain(home.map(|home| home.join(".icons")))
        .chain(system.iter().map(|folder| folder.join("icons")))
        .chain(system.iter().map(|folder| folder.join("pixmaps")))
        .collect()
}
