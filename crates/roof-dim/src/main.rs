use adler::{AppOptions, Edges, KeyboardMode, Layer, LayerOptions, Role, run_script};

fn main() -> Result<(), adler::Error> {
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "roof-dim".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: KeyboardMode::None,
            }),
            width: 0,
            height: 0,
            list_toplevels: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        Vec::new(),
    )
}
