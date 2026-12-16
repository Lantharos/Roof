use std::path::{Path, PathBuf};

use adler::taffy::prelude::*;
use adler::{
    App, AppOptions, Edges, Element, Event, Fit, Image, KeyboardMode, Layer, LayerOptions, Node,
    Picture, Role, Scene, Visual, Wake,
};
use roof_settings::Watcher;

const SVG_SIZE: u32 = 2048;

fn fill() -> Style {
    Style {
        size: Size {
            width: percent(1.0),
            height: percent(1.0),
        },
        ..Default::default()
    }
}

fn picture(path: Option<&Path>) -> Option<Picture> {
    let path = path?;
    match Image::open(path, SVG_SIZE) {
        Ok(image) => Some(Picture {
            image,
            fit: Fit::Cover,
            tint: None,
        }),
        Err(error) => {
            eprintln!("roof-wallpaper: couldn't open {}: {error}", path.display());
            None
        }
    }
}

fn main() -> Result<(), adler::Error> {
    let watcher = Watcher::new()?;
    let mut shown: Option<PathBuf> = watcher.settings().wallpaper;
    let mut scene = Scene::new(fill(), Visual::default());
    let wallpaper: Node = scene.add(scene.root(), Element::new(fill()));
    scene.set_image(wallpaper, picture(shown.as_deref()));
    let mut app = App::new(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Background,
                namespace: "wallpaper".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: KeyboardMode::None,
            }),
            width: 0,
            height: 0,
            list_toplevels: false,
            reopen_lost: false,
        },
        scene,
    )?;
    while let Some(events) = app.wait(Wake {
        deadline: None,
        fds: vec![watcher.fd()],
    })? {
        if events.iter().any(|event| matches!(event, Event::Ready(_))) {
            watcher.drain();
            let wanted = watcher.settings().wallpaper;
            if wanted != shown {
                app.scene().set_image(wallpaper, picture(wanted.as_deref()));
                shown = wanted;
            }
        }
        app.present()?;
    }
    Ok(())
}
