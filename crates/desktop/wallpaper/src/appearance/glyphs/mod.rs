mod mask;
mod names;
mod place;
mod raster;
mod sampling;
mod theme;

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::BufWriter;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, UNIX_EPOCH};

use adler::{Image, InstalledApp, installed_apps};
use raster::Raster;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use settings::Snapshot;
use theme::{Found, IconTheme};

const GLYPH_SIZE: usize = 96;
const DERIVED_FILL: f64 = 0.86;
const DERIVED_OVERSAMPLE: usize = 4;
const SETTLE: Duration = Duration::from_secs(2);
const SOURCES: &str = ".sources.json";
const ICON_THEME: &str = "/org/gnome/desktop/interface/icon-theme";
const DEFAULT_ICON_THEME: &str = "Mochi";
const FALLBACK_ICON: &str = "application-x-executable";
const CUSTOM_ICONS: &str = "luft/app-icons";
const LAYERS: &str = ".success { fill: #000 !important }
    path[d], rect[width], circle[r], ellipse[rx], ellipse[ry], polygon[points] { fill: #fff !important }";

pub(crate) fn directory() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".cache")))
        .unwrap_or_default()
        .join("kestrel/app-glyphs")
}

pub(crate) fn follow() {
    thread::Builder::new()
        .name("roof-app-glyphs".into())
        .spawn(|| {
            let watched = watch();
            loop {
                if let Err(error) = sync(&directory()) {
                    eprintln!("wallpaper: the app glyphs weren't saved: {error}");
                }
                let Some(inotify) = &watched else { return };
                wait(inotify);
            }
        })
        .expect("threads start");
}

fn watch() -> Option<OwnedFd> {
    let inotify = inotify::init(CreateFlags::CLOEXEC).ok()?;
    let changes = WatchFlags::CREATE
        | WatchFlags::DELETE
        | WatchFlags::MOVED_TO
        | WatchFlags::MOVED_FROM
        | WatchFlags::CLOSE_WRITE;
    for folder in adler::data_folders() {
        let _ = inotify::add_watch(&inotify, folder.join("applications"), changes);
    }
    if let Some(home) = data_home() {
        let _ = inotify::add_watch(&inotify, home.join(CUSTOM_ICONS), changes);
    }
    Some(inotify)
}

fn wait(inotify: &OwnedFd) {
    let mut buffer = [0u8; 4096];
    let _ = rustix::io::read(inotify, &mut buffer);
    thread::sleep(SETTLE);
    while pending(inotify) && rustix::io::read(inotify, &mut buffer).is_ok() {}
}

fn pending(inotify: &OwnedFd) -> bool {
    let mut fds = [PollFd::new(inotify, PollFlags::IN)];
    poll(&mut fds, Some(&Timespec::default())).is_ok_and(|ready| ready > 0)
}

enum SourceIcon {
    File(PathBuf),
    Named(String),
}

impl SourceIcon {
    fn of(app: &InstalledApp, custom: &HashMap<String, PathBuf>) -> Self {
        if let Some(path) = custom.get(&app.id) {
            return Self::File(path.clone());
        }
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

fn custom_icons() -> HashMap<String, PathBuf> {
    let Some(folder) = data_home().map(|home| home.join(CUSTOM_ICONS)) else {
        return HashMap::new();
    };
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|file| {
            let path = file.path();
            let name = path.file_name()?.to_str()?;
            if !name.ends_with(".png") && !name.ends_with(".svg") {
                return None;
            }
            let (id, _) = name.rsplit_once('~')?;
            Some((id.to_owned(), path))
        })
        .collect()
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

    fn render(&self) -> Result<Vec<u8>, adler::Error> {
        let symbolic = |svg: &[u8]| -> Result<Vec<u8>, adler::Error> {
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

fn derived_source(path: &Path) -> Result<Raster, adler::Error> {
    let pixels = GLYPH_SIZE * DERIVED_OVERSAMPLE;
    if path.extension().is_some_and(|extension| extension == "svg") {
        return Ok(Raster::of(&Image::open(path, pixels as u32)?));
    }
    Ok(Raster::open(path)?.fitted(pixels))
}

fn is_png(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "png")
}

fn sync(directory: &Path) -> Result<(), adler::Error> {
    fs::create_dir_all(directory)?;
    let sources_file = directory.join(SOURCES);
    let saved: HashMap<String, String> = fs::read(&sources_file)
        .ok()
        .and_then(|contents| serde_json::from_slice(&contents).ok())
        .unwrap_or_default();
    let mut sources = HashMap::new();
    let mut names = HashSet::from([SOURCES.to_owned()]);
    let theme = IconTheme::load(
        &Snapshot::current()
            .text(ICON_THEME)
            .unwrap_or_else(|| DEFAULT_ICON_THEME.to_owned()),
    );
    let custom = custom_icons();
    for app in installed_apps() {
        let name = format!("{}.png", app.id);
        names.insert(name.clone());
        let Some(source) = Source::of(&app.id, &SourceIcon::of(&app, &custom), &theme) else {
            continue;
        };
        let Some(stamp) = source.stamp() else {
            continue;
        };
        let path = directory.join(&name);
        if saved.get(&name) == Some(&stamp) && path.exists() {
            sources.insert(name, stamp);
            continue;
        }
        match source.render() {
            Ok(rgba) => {
                save(&path, &rgba)?;
                sources.insert(name, stamp);
            }
            Err(error) => eprintln!("wallpaper: couldn't draw {}'s glyph: {error}", app.id),
        }
    }
    fs::write(&sources_file, serde_json::to_vec(&sources)?)?;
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

fn save(path: &Path, rgba: &[u8]) -> Result<(), adler::Error> {
    let partial = path.with_extension("png.partial");
    let mut encoder = png::Encoder::new(
        BufWriter::new(fs::File::create(&partial)?),
        GLYPH_SIZE as u32,
        GLYPH_SIZE as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(rgba)?;
    fs::rename(partial, path)?;
    Ok(())
}
