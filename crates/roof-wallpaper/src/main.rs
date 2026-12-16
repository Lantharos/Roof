mod appearance;

use std::path::{Path, PathBuf};

use adler::taffy::prelude::*;
use adler::{
    App, AppOptions, Edges, Element, Event, Fit, GlassRole, Image, KeyboardMode, Layer,
    LayerOptions, Node, Picture, Role, Scene, Visual, Wake,
};
use roof_settings::Watcher;

use appearance::Appearance;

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

fn open(path: Option<&Path>) -> Option<Image> {
    let path = path?;
    Image::open(path, SVG_SIZE)
        .inspect_err(|error| eprintln!("roof-wallpaper: couldn't open {}: {error}", path.display()))
        .ok()
}

fn show(scene: &mut Scene, node: Node, appearance: &mut Appearance, path: Option<&Path>) {
    let image = open(path);
    appearance.sample(image.as_ref());
    scene.set_image(
        node,
        image.map(|image| Picture {
            image,
            fit: Fit::Cover,
            tint: None,
        }),
    );
}

fn main() -> Result<(), adler::Error> {
    let watcher = Watcher::new()?;
    let mut shown: Option<PathBuf> = watcher.settings().wallpaper;
    let mut scene = Scene::new(fill(), Visual::default());
    let wallpaper: Node = scene.add(scene.root(), Element::new(fill()));
    let mut appearance = Appearance::start()?;
    show(&mut scene, wallpaper, &mut appearance, shown.as_deref());
    appearance.update(&watcher.snapshot());
    let mut app = App::new(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Background,
                namespace: "wallpaper".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: KeyboardMode::None,
                glass: GlassRole::Transient,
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
                show(app.scene(), wallpaper, &mut appearance, wanted.as_deref());
                shown = wanted;
            }
            appearance.update(&watcher.snapshot());
        }
        app.present()?;
    }
    Ok(())
}
