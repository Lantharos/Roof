mod input;
mod layouts;

use adler::{AppOptions, Edges, KeyboardMode, Layer, LayerOptions, Role, run_script};
use input::KeyboardFeed;
use roof_settings::DesktopFeed;

const STARTING_HEIGHT: u32 = 1;

fn main() -> Result<(), adler::Error> {
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "keyboard".into(),
                anchor: Edges {
                    top: false,
                    bottom: true,
                    left: true,
                    right: true,
                },
                exclusive_zone: 0,
                keyboard: KeyboardMode::None,
            }),
            width: 0,
            height: STARTING_HEIGHT,
            list_toplevels: false,
            reopen_lost: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(DesktopFeed::new()?),
            Box::new(KeyboardFeed::connect()?),
        ],
    )
}
