mod mask;
mod names;
mod place;
mod raster;
mod sampling;
mod theme;
mod watch;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::UNIX_EPOCH;

use adler_apps::{InstalledApp, installed_apps, own_icons};
use adler_scene::Image;
use pictures::kept;

use super::icons::Order;
use crate::wallpaper::Error;
pub(super) use raster::Raster;
use theme::{Found, IconTheme};
use watch::Changes;

pub(super) const GLYPH_SIZE: usize = 96;
const DERIVED_FILL: f64 = 0.86;
const DERIVED_OVERSAMPLE: usize = 4;
const SOURCES: &str = ".sources.json";
const OWN_GLYPHS: &str = "icons/hicolor/symbolic/apps";
const FALLBACK_ICON: &str = "application-x-executable";
const LAYERS: &str = ".success { fill: #000 !important }
    path[d], rect[width], circle[r], ellipse[rx], ellipse[ry], polygon[points] { fill: #fff !important }";

pub(super) fn directory() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".cache")))
        .unwrap_or_default()
        .join("kestrel/app-glyphs")
}

pub(super) fn sources() -> PathBuf {
    directory().join(SOURCES)
}

pub(super) fn follow(icons: Sender<Order>) {
    thread::Builder::new()
        .name("roof-app-glyphs".into())
        .spawn(move || {
            let mut changes = Changes::new();
            loop {
                match sync(&directory(), changes.icon_theme()) {
                    Ok(()) => icons
                        .send(Order::Glyphs)
                        .expect("the icons are drawn as long"),
                    Err(error) => {
                        eprintln!("wallpaper: the app glyphs weren't saved: {error}");
                    }
                }
                if !changes.wait() {
                    return;
                }
            }
        })
        .expect("threads start");
}

enum SourceIcon {
    File(PathBuf),
    Named(String),
}

impl SourceIcon {
    fn of(app: &InstalledApp) -> Self {
        let icon = app.icon_name.as_deref().unwrap_or(FALLBACK_ICON);
        if Path::new(icon).is_absolute() {
            return Self::File(icon.into());
        }
        let name = [".png", ".svg", ".xpm"]
            .iter()
            .find_map(|extension| icon.strip_suffix(extension))
            .unwrap_or(icon);
        Self::Named(name.strip_suffix("-symbolic").unwrap_or(name).to_owned())
    }
}

fn data_home() -> Option<PathBuf> {
    env::var_os("XDG_DATA_HOME")
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".local/share")))
}

enum Source {
    Glyph(PathBuf),
    Shipped(String, &'static [u8]),
    Derived(PathBuf),
}

impl Source {
    /// Drawn from the icon the person picked, unless they picked a glyph too.
    fn own(id: &str, icon: &Path) -> Self {
        data_home()
            .map(|home| home.join(format!("{OWN_GLYPHS}/{id}-symbolic.svg")))
            .filter(|glyph| glyph.exists())
            .map_or_else(|| Self::Derived(icon.to_owned()), Self::Glyph)
    }

    fn of(id: &str, icon: &SourceIcon, theme: &IconTheme) -> Option<Self> {
        let themed = match icon {
            SourceIcon::File(_) => None,
            SourceIcon::Named(name) => Some(name.as_str()),
        };
        if let Some(found) = theme.choose(&names::glyph_names(id, themed), GLYPH_SIZE as i32) {
            return Some(Self::found(found, Self::Glyph));
        }
        match icon {
            SourceIcon::File(path) => path.exists().then(|| Self::Derived(path.clone())),
            SourceIcon::Named(name) => theme
                .choose(
                    &[name.clone(), format!("{name}-symbolic")],
                    (GLYPH_SIZE * DERIVED_OVERSAMPLE) as i32,
                )
                .map(|found| Self::found(found, Self::Derived)),
        }
    }

    fn found(found: Found, file: fn(PathBuf) -> Self) -> Self {
        match found {
            Found::File(path) => file(path),
            Found::Shipped(name) => {
                let svg = names::shipped_glyph(&name).expect("shipped glyphs are found by name");
                Self::Shipped(name, svg)
            }
        }
    }

    fn stamp(&self) -> Option<String> {
        let origin = match self {
            Self::Glyph(path) | Self::Derived(path) => {
                let metadata = fs::metadata(path).ok()?;
                let modified = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
                format!(
                    "{} {} {}",
                    path.display(),
                    metadata.len(),
                    modified.as_nanos()
                )
            }
            Self::Shipped(name, svg) => {
                let mut hasher = DefaultHasher::new();
                svg.hash(&mut hasher);
                format!("{name} {:x}", hasher.finish())
            }
        };
        Some(format!(
            "{} {GLYPH_SIZE} {origin}",
            env!("CARGO_PKG_VERSION")
        ))
    }

    fn render(&self) -> Result<Vec<u8>, Error> {
        let symbolic = |svg: &[u8]| -> Result<Vec<u8>, Error> {
            let image = Image::styled_svg(svg, GLYPH_SIZE as u32, LAYERS)?;
            Ok(place::place(
                &mask::symbolic(&Raster::of(&image)),
                GLYPH_SIZE as f64,
                GLYPH_SIZE,
            ))
        };
        Ok(match self {
            Self::Glyph(path) if is_png(path) => place::place(
                &mask::symbolic(&Raster::open(path)?.fitted(GLYPH_SIZE)),
                GLYPH_SIZE as f64,
                GLYPH_SIZE,
            ),
            Self::Glyph(path) => symbolic(&fs::read(path)?)?,
            Self::Shipped(_, svg) => symbolic(svg)?,
            Self::Derived(path) => place::place(
                &mask::derived(&derived_source(path)?),
                GLYPH_SIZE as f64 * DERIVED_FILL,
                GLYPH_SIZE,
            ),
        })
    }
}

fn derived_source(path: &Path) -> Result<Raster, Error> {
    let pixels = GLYPH_SIZE * DERIVED_OVERSAMPLE;
    if path.extension().is_some_and(|extension| extension == "svg") {
        return Ok(Raster::of(&Image::open(path, pixels as u32)?));
    }
    Ok(Raster::open(path)?.fitted(pixels))
}

fn is_png(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "png")
}

fn sync(directory: &Path, icon_theme: &str) -> Result<(), Error> {
    fs::create_dir_all(directory)?;
    let sources_file = sources();
    let saved: HashMap<String, String> = fs::read(&sources_file)
        .ok()
        .and_then(|contents| serde_json::from_slice(&contents).ok())
        .unwrap_or_default();
    let mut kept_sources = BTreeMap::new();
    let mut names = HashSet::from([SOURCES.to_owned()]);
    let theme = IconTheme::load(icon_theme);
    let custom = own_icons();
    for app in installed_apps() {
        let name = format!("{}.png", app.id);
        names.insert(name.clone());
        let source = match custom.get(&app.id) {
            Some(icon) => Some(Source::own(&app.id, icon)),
            None => Source::of(&app.id, &SourceIcon::of(&app), &theme),
        };
        let Some(source) = source else {
            continue;
        };
        let Some(stamp) = source.stamp() else {
            continue;
        };
        let path = directory.join(&name);
        if saved.get(&name) == Some(&stamp) && path.exists() {
            kept_sources.insert(name, stamp);
            continue;
        }
        match source.render() {
            Ok(rgba) => {
                kept::write_rgba(&path, (GLYPH_SIZE as u32, GLYPH_SIZE as u32), &rgba)?;
                kept_sources.insert(name, stamp);
            }
            Err(error) => eprintln!("wallpaper: couldn't draw {}'s glyph: {error}", app.id),
        }
    }
    fs::write(&sources_file, serde_json::to_vec(&kept_sources)?)?;
    for entry in fs::read_dir(directory)?.flatten() {
        if !entry
            .file_name()
            .to_str()
            .is_some_and(|name| names.contains(name))
        {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
