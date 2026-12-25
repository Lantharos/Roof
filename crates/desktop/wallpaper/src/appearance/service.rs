use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;

use zbus::fdo::Properties;
use zbus::names::InterfaceName;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, Variant, interface};

use super::Published;

const NAME: &str = "com.lantharos.Roof.Appearance";
const PATH: &str = "/com/lantharos/Roof/Appearance";

type Map = HashMap<String, String>;

struct Appearance(Published);

#[interface(name = "com.lantharos.Roof.Appearance")]
impl Appearance {
    #[zbus(property)]
    fn accent_color(&self) -> &str {
        &self.0.accent
    }

    #[zbus(property)]
    fn wallpaper_accent_color(&self) -> &str {
        &self.0.wallpaper_accent
    }

    #[zbus(property)]
    fn pure_black(&self) -> bool {
        self.0.pure_black
    }

    #[zbus(property)]
    fn light_colors(&self) -> Map {
        self.0.light.colors.clone()
    }

    #[zbus(property)]
    fn dark_colors(&self) -> Map {
        self.0.dark.colors.clone()
    }

    #[zbus(property)]
    fn light_terminal_colors(&self) -> Map {
        self.0.light.terminal.clone()
    }

    #[zbus(property)]
    fn dark_terminal_colors(&self) -> Map {
        self.0.dark.terminal.clone()
    }

    #[zbus(property)]
    fn app_icons(&self) -> Map {
        self.0.app_icons.clone()
    }

    #[zbus(property)]
    fn wallpaper_chroma(&self) -> f64 {
        self.0.wallpaper_chroma
    }
}

fn changes(before: &Published, now: &Published) -> HashMap<&'static str, Variant<'static>> {
    let map =
        |name, before: &Map, now: &Map| (before != now).then(|| (name, Variant::from(now.clone())));
    let text = |name, before: &String, now: &String| {
        (before != now).then(|| (name, Variant::from(now.clone())))
    };
    [
        text("AccentColor", &before.accent, &now.accent),
        text(
            "WallpaperAccentColor",
            &before.wallpaper_accent,
            &now.wallpaper_accent,
        ),
        (before.pure_black != now.pure_black).then(|| ("PureBlack", Variant::from(now.pure_black))),
        map("LightColors", &before.light.colors, &now.light.colors),
        map("DarkColors", &before.dark.colors, &now.dark.colors),
        map(
            "LightTerminalColors",
            &before.light.terminal,
            &now.light.terminal,
        ),
        map(
            "DarkTerminalColors",
            &before.dark.terminal,
            &now.dark.terminal,
        ),
        map("AppIcons", &before.app_icons, &now.app_icons),
        (before.wallpaper_chroma != now.wallpaper_chroma)
            .then(|| ("WallpaperChroma", Variant::from(now.wallpaper_chroma))),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub(super) struct Service {
    connection: Connection,
}

impl Service {
    pub(super) fn start() -> zbus::Result<Self> {
        let (served, ready) = mpsc::channel();
        thread::Builder::new()
            .name("roof-appearance".into())
            .spawn(move || {
                zbus::block_on(async {
                    let connection = zbus::connection::Builder::session()
                        .name(NAME)
                        .serve_at(PATH, Appearance(Published::default()))
                        .build()
                        .await;
                    let failed = connection.is_err();
                    if served.send(connection).is_err() || failed {
                        return;
                    }
                    std::future::pending().await
                })
            })
            .map_err(|error| zbus::Error::Failure(error.to_string()))?;
        let connection = ready
            .recv()
            .map_err(|_| zbus::Error::Failure("the appearance thread stopped".into()))??;
        Ok(Self { connection })
    }

    pub(super) fn publish(&self, published: Published) {
        let announced = zbus::block_on(async {
            let appearance = self
                .connection
                .object_server()
                .interface::<_, Appearance>(PATH)
                .await?;
            let before = std::mem::replace(&mut appearance.get_mut().await.0, published);
            let changed = changes(&before, &appearance.get().await.0);
            Properties::properties_changed(
                &SignalEmitter::new(&self.connection, PATH)?,
                InterfaceName::from_static_str_unchecked(NAME),
                changed,
                Cow::Borrowed(&[]),
            )
            .await
        });
        if let Err(error) = announced {
            eprintln!("wallpaper: the colours weren't announced: {error}");
        }
    }
}
