mod actions;
mod brightness;
mod desktop;
mod dictation;
mod idle;
mod keys;
mod notice;
mod sound;
mod system;

use adler::{AppOptions, Edges, GlassRole, KeyboardMode, Layer, LayerOptions, Role, run_script};
use roof_i18n::{LocaleFeed, Localizer, localizer};
use roof_settings::DesktopFeed;
use roof_status::outbox;

use actions::Actions;
use dictation::DictationFeed;
use keys::KeysFeed;
use notice::Osd;

static L10N: Localizer = localizer!("../../locales", ["osd", "shell"]);

const ROOM: (u32, u32) = (640, 96);

fn main() -> Result<(), adler::Error> {
    let (outbox, inbox) = outbox::channel()?;
    let osd = Osd::start(outbox.clone())?;
    let keys = KeysFeed::new()?;
    let (dictation, speech) = DictationFeed::connect()?;
    let actions = Actions::start(osd, outbox, inbox, keys.shared())?;
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "osd".into(),
                anchor: Edges {
                    top: false,
                    bottom: true,
                    left: false,
                    right: false,
                },
                exclusive_zone: 0,
                keyboard: KeyboardMode::None,
                glass: GlassRole::Transient,
            }),
            width: ROOM.0,
            height: ROOM.1,
            list_toplevels: true,
            reopen_lost: false,
        },
        include_str!(concat!(env!("OUT_DIR"), "/main.js")),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(DesktopFeed::new()?),
            Box::new(roof_status::appearance::AppearanceFeed::start()?),
            Box::new(keys),
            Box::new(actions),
            Box::new(dictation),
            Box::new(speech),
        ],
    )
}
