mod account;

use adler::{AppOptions, Edges, KeyboardMode, Layer, LayerOptions, Role, run_script};
use roof_settings::DesktopFeed;

fn main() -> Result<(), adler::Error> {
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "start".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: KeyboardMode::Exclusive,
            }),
            width: 0,
            height: 0,
            list_toplevels: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![Box::new(DesktopFeed::new()?), Box::new(account::Account)],
    )
}
