mod feeds;

use adler::{AppOptions, Edges, KeyboardMode, Layer, LayerOptions, Role, run_script};

fn main() -> Result<(), adler::Error> {
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Top,
                namespace: "taskbar".into(),
                anchor: Edges {
                    bottom: true,
                    left: true,
                    right: true,
                    top: false,
                },
                exclusive_zone: 0,
                keyboard: KeyboardMode::None,
            }),
            width: 0,
            height: 1,
            list_toplevels: true,
            reopen_lost: true,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(roof_settings::DesktopFeed::new()?),
            Box::new(feeds::Status::start()?),
            Box::new(roof_settings::Account),
            Box::new(feeds::Tray::start()?),
            Box::new(feeds::Center::start()?),
            Box::new(feeds::Quick::start()?),
            Box::new(feeds::Launchers::start()?),
        ],
    )
}
