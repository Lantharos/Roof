mod feeds;

use adler::{AppOptions, Edges, GlassRole, KeyboardMode, Layer, LayerOptions, Role, run_script};
use i18n::{LocaleFeed, Localizer, localizer};

static L10N: Localizer = localizer!(
    "../../../locales",
    [
        "taskbar",
        "start",
        "quick-settings",
        "notifications",
        "shell"
    ]
);

fn main() -> Result<(), adler::Error> {
    i18n::share_with_apps();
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
                glass: GlassRole::Taskbar,
            }),
            width: 0,
            height: 1,
            list_toplevels: true,
            reopen_lost: true,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(settings::DesktopFeed::new()?),
            Box::new(status::appearance::AppearanceFeed::start()?),
            Box::new(feeds::Status::start()?),
            Box::new(settings::Account),
            Box::new(feeds::Tray::start()?),
            Box::new(feeds::Center::start()?),
            Box::new(feeds::Quick::start()?),
            Box::new(feeds::Launchers::start()?),
            Box::new(feeds::Floor::start()?),
            Box::new(feeds::Focus::start()?),
        ],
    )
}
