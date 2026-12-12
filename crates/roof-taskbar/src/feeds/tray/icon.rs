use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::picture;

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
    picture::store_rgba(width as u32, height as u32, &rgba)
}
