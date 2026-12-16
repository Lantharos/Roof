mod recent;

use adler::{AppOptions, Edges, GlassRole, KeyboardMode, Layer, LayerOptions, Role, run_script};
use recent::RecentFeed;
use roof_i18n::{LocaleFeed, Localizer, localizer};
use roof_settings::DesktopFeed;

static L10N: Localizer = localizer!("../../locales", ["switchers", "shell"]);

fn main() -> Result<(), adler::Error> {
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "roof-switcher".into(),
                anchor: Edges {
                    left: true,
                    right: true,
                    ..Edges::default()
                },
                exclusive_zone: 0,
                keyboard: KeyboardMode::Exclusive,
                glass: GlassRole::Transient,
            }),
            width: 1,
            height: 1,
            list_toplevels: false,
            reopen_lost: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(DesktopFeed::new()?),
            Box::new(RecentFeed::start()?),
        ],
    )
}
