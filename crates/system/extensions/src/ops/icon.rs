use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Resolvers, Tree},
};
use std::path::Path;
use tones::seeds::{accent_color, wallpaper_seeds};

const SIZE: u32 = 32;

pub(super) fn svg(path: &Path, limit: u32) -> Option<image::RgbaImage> {
    let bytes = std::fs::read(path).ok()?;
    let tree = Tree::from_data(&bytes, &Options::default(), &Resolvers::default()).ok()?;
    let size = tree.size();
    let scale = limit as f32 / size.width().max(size.height());
    let width = (size.width() * scale).round().max(1.) as u32;
    let height = (size.height() * scale).round().max(1.) as u32;
    let mut pixmap = Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Some(image::RgbaImage::from_fn(width, height, |x, y| {
        let pixel = pixmap.pixel(x, y).expect("inside pixmap").demultiply();
        image::Rgba([pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()])
    }))
}

pub(super) fn color(path: &Path) -> Option<[f32; 3]> {
    let image = if path.extension().is_some_and(|extension| extension == "svg") {
        svg(path, SIZE)?
    } else {
        image::open(path).ok()?.thumbnail(SIZE, SIZE).into_rgba8()
    };
    let bytes = image.as_raw();
    let colors: Vec<_> = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[3] >= 128)
        .map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .collect();
    if colors.is_empty() {
        return None;
    }
    let seed = *wallpaper_seeds(&colors).first()?;
    Some(accent_color(seed).map(|channel| f32::from(channel) / 255.0))
}
