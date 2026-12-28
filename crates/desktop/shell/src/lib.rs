mod audio;
mod awake;
mod capture;
mod connections;
mod devices;
mod feeds;
mod lanes;
mod osd;
mod overlays;
mod paste;
mod pickers;
mod share;

use ::feeds::LocaleFeed;
use ::feeds::appearance::AppearanceFeed;
use ::feeds::outbox;
use adler::{AppOptions, Edges, GlassRole, KeyboardMode, Layer, LayerOptions, Role, run_script};
use backdrop::Backdrop;
use i18n::{Localizer, localizer};

static L10N: Localizer = localizer!(
    "../../../locales",
    [
        "taskbar",
        "start",
        "quick-settings",
        "notifications",
        "osd",
        "switchers",
        "session",
        "shell",
        "capture"
    ]
);

pub fn run() -> Result<(), adler::Error> {
    i18n::share_with_apps();
    let (outbox, inbox) = outbox::channel()?;
    let appearance = AppearanceFeed::start()?;
    let share = share::SendSheet::start()?;
    let pickers = pickers::Pickers::start(share.texts())?;
    connections::watch(pickers.copier())?;
    let dim = overlays::Dim::start()?;
    let notices = osd::Osd::start(outbox.clone());
    let keys = osd::KeysFeed::new()?;
    let (dictation, speech) = osd::DictationFeed::connect()?;
    let sound = osd::sound::start(notices.clone())?;
    let capture = capture::Capture::start(notices.clone(), sound.clone())?;
    let privacy = feeds::Privacy::start(sound.clone())?;
    let alerts = overlays::Alerts::connect(sound.clone())?;
    let players = feeds::Players::default();
    let actions = osd::Actions::start(
        notices,
        outbox,
        inbox,
        keys.shared(),
        dim.fader(),
        sound,
        players.clone(),
    )?;
    adler::report_script_errors(luft_dbus::panics::script_failed);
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
        adler::interface!("main"),
        vec![
            Box::new(LocaleFeed::new(&L10N)?),
            Box::new(::feeds::Startup::default()),
            Box::new(::feeds::DesktopFeed::new()?),
            Box::new(::feeds::Clock::new()?),
            Box::new(appearance.ready()),
            Box::new(feeds::Status::start()?),
            Box::new(::feeds::Account),
            Box::new(feeds::Tray::start()?),
            Box::new(feeds::Center::start(players)?),
            Box::new(feeds::Notices::start()),
            Box::new(feeds::Sharing::connect()?),
            Box::new(feeds::Extensions::start()?),
            Box::new(feeds::Printing::start()?),
            Box::new(privacy),
            Box::new(feeds::Quick::start()?),
            Box::new(feeds::Monitors::connect()?),
            Box::new(feeds::Launchers::start()?),
            Box::new(feeds::Floor::start()?),
            Box::new(feeds::Start::new()?),
            Box::new(pickers),
            Box::new(share),
            Box::new(keys),
            Box::new(osd::pens::Pens::connect()?),
            Box::new(osd::sound::Plugged::start()?),
            Box::new(actions),
            Box::new(dictation),
            Box::new(speech),
            Box::new(overlays::RecentFeed::start()),
            Box::new(overlays::Session::start()?),
            Box::new(alerts),
            Box::new(dim),
            Box::new(Backdrop::start()?),
            Box::new(capture),
        ],
    )
}
