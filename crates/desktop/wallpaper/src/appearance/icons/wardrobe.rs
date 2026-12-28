use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::ErrorKind;
use std::iter;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use adler_apps::{GLASS_LOOK, STYLED_NOW, styled_icons};
use pictures::kept;

use super::super::glyphs::{self, Raster};
use super::Paint;
use super::bake::{ICON_SIZE, bake};
use crate::wallpaper::Error;

pub(in super::super) enum Order {
    /// Shows every app in this paint, or with its own icon.
    Wear(Option<Paint>),
    /// The glyphs are drawn and up to date.
    Glyphs,
}

pub(in super::super) fn follow() -> Sender<Order> {
    let folder = styled_icons().expect("there is a home folder");
    let (sender, orders) = channel();
    thread::Builder::new()
        .name("roof-app-icons".into())
        .spawn(move || work(&folder, &orders))
        .expect("threads start");
    sender
}

fn work(folder: &Path, orders: &Receiver<Order>) {
    let mut wanted = None;
    let mut glyphs = false;
    while let Ok(order) = orders.recv() {
        for order in iter::once(order).chain(orders.try_iter()) {
            match order {
                Order::Wear(paint) => wanted = Some(paint),
                Order::Glyphs => glyphs = true,
            }
        }
        let shown = match wanted {
            Some(Some(paint)) if glyphs => dress(folder, &paint),
            Some(None) => undress(folder),
            _ => Ok(()),
        };
        if let Err(error) = shown {
            eprintln!("wallpaper: the app icons weren't drawn: {error}");
        }
    }
}

fn dress(folder: &Path, paint: &Paint) -> Result<(), Error> {
    let look = look_of(paint)?;
    let link = folder.join(STYLED_NOW);
    let before = fs::read_link(&link).ok();
    if before.as_deref() == Some(Path::new(&look)) {
        return Ok(());
    }
    let drawn = folder.join(&look);
    fs::create_dir_all(&drawn)?;
    for file in fs::read_dir(glyphs::directory())?.flatten() {
        let path = file.path();
        if path.extension().is_some_and(|extension| extension == "png") {
            let icon = bake(paint, &Raster::open(&path)?);
            let size = (ICON_SIZE as u32, ICON_SIZE as u32);
            kept::write_rgba(&drawn.join(file.file_name()), size, &icon)?;
        }
    }
    let next = folder.join("next");
    let _ = fs::remove_file(&next);
    symlink(&look, &next)?;
    fs::rename(&next, &link)?;
    for old in fs::read_dir(folder)?.flatten() {
        let name = old.file_name();
        let kept = name == *STYLED_NOW
            || name == *look
            || before.as_ref().is_some_and(|before| name == **before);
        if !kept {
            fs::remove_dir_all(old.path())?;
        }
    }
    Ok(())
}

fn undress(folder: &Path) -> Result<(), Error> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

fn look_of(paint: &Paint) -> Result<String, Error> {
    let mut hasher = DefaultHasher::new();
    env!("CARGO_PKG_VERSION").hash(&mut hasher);
    format!("{paint:?}").hash(&mut hasher);
    fs::read(glyphs::sources())?.hash(&mut hasher);
    let kind = if paint.is_glass() { GLASS_LOOK } else { "" };
    Ok(format!("{kind}{:016x}", hasher.finish()))
}
