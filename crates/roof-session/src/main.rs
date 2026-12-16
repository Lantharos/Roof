mod session;

use adler::{AppOptions, Edges, GlassRole, KeyboardMode, Layer, LayerOptions, Role, run_script};
use roof_i18n::{LocaleFeed, Localizer, localizer};
use roof_settings::DesktopFeed;
use session::{Asked, Session};

static L10N: Localizer = localizer!("../../locales", ["session", "shell"]);

fn main() -> Result<(), adler::Error> {
    let asked = Asked::from_args()
        .ok_or("roof-session needs logout, shutdown, restart, update-restart or power, and the seconds to wait")?;
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "session".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: KeyboardMode::Exclusive,
                glass: GlassRole::Transient,
            }),
            width: 0,
            height: 0,
            list_toplevels: false,
            reopen_lost: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(DesktopFeed::new()?),
            Box::new(roof_status::appearance::AppearanceFeed::start()?),
            Box::new(Session::start(asked)?),
        ],
    )
}
