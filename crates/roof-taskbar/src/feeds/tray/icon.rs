use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

const FOLDER: &str = "roof-tray";
const LARGEST_SIDE: i32 = 1024;
const WANTED_SIDE: i32 = 32;

pub(super) type Pixmap = (i32, i32, Vec<u8>);

pub(super) fn resolve(name: &str, theme: &str, pixmaps: &[Pixmap]) -> Value {
    let search = (!theme.is_empty()).then(|| Path::new(theme));
    adler::find_icon(name, search)
        .or_else(|| {
            best_pixmap(pixmaps)
                .and_then(|(width, height, argb)| store_pixmap(*width, *height, argb))
        })
        .map_or(Value::Null, |path| describe(&path))
}

pub(super) fn describe(path: &Path) -> Value {
    let symbolic = path
        .file_stem()
        .is_some_and(|stem| stem.to_string_lossy().ends_with("-symbolic"));
    json!({ "src": path, "symbolic": symbolic })
}

fn best_pixmap(pixmaps: &[Pixmap]) -> Option<&Pixmap> {
    let drawable = pixmaps.iter().filter(|(width, height, data)| {
        (1..=LARGEST_SIDE).contains(width)
            && (1..=LARGEST_SIDE).contains(height)
            && data.len() >= (width * height * 4) as usize
    });
    drawable.min_by_key(|(width, _, _)| {
        if *width >= WANTED_SIDE {
            width - WANTED_SIDE
        } else {
            LARGEST_SIDE + WANTED_SIDE - width
        }
    })
}

fn store_pixmap(width: i32, height: i32, argb: &[u8]) -> Option<PathBuf> {
    let rgba: Vec<u8> = argb[..(width * height * 4) as usize]
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[alpha, red, green, blue]| [red, green, blue, alpha])
        .collect();
    let path = stored(&rgba, "png")?;
    if path.exists() {
        return Some(path);
    }
    let file = fs::File::create(&path).ok()?;
    let mut encoder = png::Encoder::new(file, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().ok()?.write_image_data(&rgba).ok()?;
    Some(path)
}

pub(super) fn store_png(bytes: &[u8]) -> Option<PathBuf> {
    let path = stored(bytes, "png")?;
    if !path.exists() {
        fs::write(&path, bytes).ok()?;
    }
    Some(path)
}

fn stored(bytes: &[u8], extension: &str) -> Option<PathBuf> {
    let folder = PathBuf::from(env::var_os("XDG_RUNTIME_DIR")?).join(FOLDER);
    fs::create_dir_all(&folder).ok()?;
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    Some(folder.join(format!("{:016x}.{extension}", hasher.finish())))
}
