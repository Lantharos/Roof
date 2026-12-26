mod pick;
mod polkit;
mod preview;
mod prompt;
mod updates;

use adler::{
    AppOptions, Edges, Feed, GlassRole, KeyboardMode, Layer, LayerOptions, Role, run_script,
};
use feeds::LocaleFeed;
use feeds::appearance::AppearanceFeed;
use feeds::{Account, DesktopFeed, Sounds};
use i18n::{Localizer, localizer};

static L10N: Localizer = localizer!("../../../locales", ["prompt", "tandem", "sign-in", "shell"]);

fn main() -> Result<(), adler::Error> {
    luft_dbus::panics::report();
    auth::never_dump();
    let (prompt, companions) =
        prompt::Prompt::from_args().ok_or("prompt needs a kind and its details")?;
    let mut feeds: Vec<Box<dyn Feed>> = vec![
        Box::new(LocaleFeed::new(&L10N)?),
        Box::new(DesktopFeed::new()?),
        Box::new(AppearanceFeed::start()?.ready()),
        Box::new(Sounds::start()?),
    ];
    match prompt.kind() {
        "account" => feeds.push(Box::new(Account)),
        "apps" => feeds.push(Box::new(updates::Updates::listen("choices")?)),
        "keyring" => feeds.push(Box::new(updates::Updates::listen("keyring")?)),
        "wallpaper" => feeds.push(Box::new(preview::Preview::start(prompt.picture())?)),
        _ => {}
    }
    feeds.extend(companions);
    let lists_windows = prompt.lists_windows();
    feeds.push(Box::new(prompt));
    adler::report_script_errors(luft_dbus::panics::script_failed);
    run_script(
        AppOptions {
            role: Role::Layer(LayerOptions {
                layer: Layer::Overlay,
                namespace: "prompt".into(),
                anchor: Edges::ALL,
                exclusive_zone: -1,
                keyboard: KeyboardMode::Exclusive,
                glass: GlassRole::Transient,
            }),
            width: 0,
            height: 0,
            list_toplevels: lists_windows,
            reopen_lost: false,
        },
        adler::interface!("main"),
        feeds,
    )
}
