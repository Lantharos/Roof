use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

const FOLDER: &str = "roof-pictures";

pub(crate) fn store_rgba(width: u32, height: u32, rgba: &[u8]) -> Option<PathBuf> {
    let path = stored(rgba, "png")?;
    if path.exists() {
        return Some(path);
    }
    let file = fs::File::create(&path).ok()?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().ok()?.write_image_data(rgba).ok()?;
    Some(path)
}

pub(crate) fn store_png(bytes: &[u8]) -> Option<PathBuf> {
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
