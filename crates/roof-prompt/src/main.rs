mod pick;
mod prompt;

use adler::{AppOptions, Edges, KeyboardMode, Layer, LayerOptions, Role, run_script};
use roof_settings::DesktopFeed;

fn main() -> Result<(), adler::Error> {
    let prompt = prompt::Prompt::from_args().ok_or("roof-prompt needs a kind and its details")?;
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "prompt".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: KeyboardMode::Exclusive,
            }),
            width: 0,
            height: 0,
            list_toplevels: prompt.lists_windows(),
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![Box::new(DesktopFeed::new()?), Box::new(prompt)],
    )
}
