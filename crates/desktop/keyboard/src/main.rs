mod input;

use adler::{AppOptions, Edges, GlassRole, KeyboardMode, Layer, LayerOptions, Role, run_script};
use feeds::{DesktopFeed, LocaleFeed, Sounds};
use i18n::{Localizer, localizer};
use input::KeyboardFeed;

static L10N: Localizer = localizer!("../../../locales", ["keyboard", "shell"]);

const STARTING_HEIGHT: u32 = 1;

fn main() -> Result<(), adler::Error> {
    luft_dbus::panics::report();
    let mut input = KeyboardFeed::connect()?;
    input.wait_until_needed()?;
    adler::report_script_errors(luft_dbus::panics::script_failed);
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
                glass: GlassRole::Transient,
            }),
            width: 0,
            height: STARTING_HEIGHT,
            list_toplevels: false,
            reopen_lost: false,
        },
        adler::interface!("main"),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(DesktopFeed::new()?),
            Box::new(keyboard::Layouts::default()),
            Box::new(input),
            Box::new(Sounds::start()?),
        ],
    )
}
