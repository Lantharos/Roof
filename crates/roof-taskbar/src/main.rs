use adler::{AppOptions, Edges, Layer, LayerOptions, Role, run_script};

const HEIGHT: u32 = 64;

fn main() -> Result<(), adler::Error> {
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Bottom,
                namespace: "taskbar".into(),
                anchor: Edges {
                    bottom: true,
                    left: true,
                    right: true,
                    top: false,
                },
                exclusive_zone: HEIGHT as i32,
                keyboard: false,
            }),
            width: 0,
            height: HEIGHT,
            list_toplevels: true,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
    )
}
