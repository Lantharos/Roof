use std::env;
use std::os::fd::BorrowedFd;

use adler::{
    AppOptions, Edges, Feed, GlassRole, KeyboardMode, Layer, LayerOptions, Role, Update, run_script,
};

const IDLE_FADE_MS: u32 = 10_000;
const FAREWELL_FADE_MS: u32 = 250;

struct Fade(Option<String>);

impl Feed for Fade {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        self.0
            .take()
            .map(|json| Update {
                topic: "fade",
                json,
            })
            .into_iter()
            .collect()
    }
}

fn main() -> Result<(), adler::Error> {
    let farewell = env::args().nth(1).as_deref() == Some("farewell");
    let fade = if farewell {
        format!(r#"{{"ms":{FAREWELL_FADE_MS},"hidePointer":true}}"#)
    } else {
        format!(r#"{{"ms":{IDLE_FADE_MS},"hidePointer":false}}"#)
    };
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "roof-dim".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: if farewell {
                    KeyboardMode::Exclusive
                } else {
                    KeyboardMode::None
                },
                glass: GlassRole::Transient,
            }),
            width: 0,
            height: 0,
            list_toplevels: false,
            reopen_lost: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![Box::new(Fade(Some(fade)))],
    )
}
