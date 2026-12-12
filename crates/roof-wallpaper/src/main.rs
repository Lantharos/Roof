mod settings;

use adler::taffy::prelude::*;
use adler::{
    App, AppOptions, Edges, Element, Event, Fit, Image, Layer, LayerOptions, Role, Scene, Visual,
};

const SVG_SIZE: u32 = 2048;

fn main() -> Result<(), adler::Error> {
    let fill = Style {
        size: Size {
            width: percent(1.0),
            height: percent(1.0),
        },
        ..Default::default()
    };
    let mut scene = Scene::new(fill.clone(), Visual::default());
    if let Some(path) = settings::wallpaper() {
        let image = Image::open(&path, SVG_SIZE)?;
        scene.add(scene.root(), Element::new(fill).image(image, Fit::Cover));
    }
    App::new(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Background,
                namespace: "wallpaper".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: false,
            }),
            width: 0,
            height: 0,
            list_toplevels: false,
        },
        scene,
    )?
    .run(|_, _, event| match event {
        Event::Click(_) | Event::Key(_) | Event::Toplevels => {}
    })
}
