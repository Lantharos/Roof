mod session;

use std::env;

use adler::{AppOptions, Edges, KeyboardMode, Layer, LayerOptions, Role, run_script};
use roof_settings::DesktopFeed;
use session::{Ending, Session};

fn main() -> Result<(), adler::Error> {
    let ending = env::args()
        .nth(1)
        .and_then(|name| Ending::named(&name))
        .ok_or("roof-session needs logout, shutdown or restart")?;
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "session".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: KeyboardMode::Exclusive,
            }),
            width: 0,
            height: 0,
            list_toplevels: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(DesktopFeed::new()?),
            Box::new(Session::start(ending)?),
        ],
    )
}
