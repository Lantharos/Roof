use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc;
use std::thread;

use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, fdo, interface};

use super::Published;
use super::themes;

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

    async fn customise(
        &self,
        part: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        refuse_sandboxed(&header, connection).await?;
        if !matches!(
            part.as_str(),
            "" | "wallpaper" | "taskbar" | "colour" | "themes" | "lock"
        ) {
            return Err(fdo::Error::InvalidArgs(part));
        }
        Self::customise_requested(&emitter, &part).await?;
        Ok(())
    }

    #[zbus(signal)]
    async fn customise_requested(emitter: &SignalEmitter<'_>, part: &str) -> zbus::Result<()>;

    async fn import_theme(
        &self,
        uri: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<()> {
        refuse_sandboxed(&header, connection).await?;
        let archive = settings::to_path(&uri)
            .ok_or_else(|| fdo::Error::InvalidArgs(format!("{uri} isn't a file")))?;
        let failed = |error: &dyn std::fmt::Display| fdo::Error::Failed(error.to_string());
        let imported = themes::import(&archive).map_err(|error| failed(&error))?;
        settings::change(connection, &imported.changes)
            .await
            .map_err(|error| failed(&error))?;
        imported.applied().map_err(|error| failed(&error))
    }
}

async fn refuse_sandboxed(header: &Header<'_>, connection: &Connection) -> fdo::Result<()> {
    let sender = header
        .sender()
        .ok_or_else(|| fdo::Error::AccessDenied("The caller is unknown".into()))?;
    let caller = fdo::DBusProxy::new(connection)
        .await?
        .get_connection_unix_process_id(sender.clone().into())
        .await?;
    if Path::new(&format!("/proc/{caller}/root/.flatpak-info")).exists() {
        return Err(fdo::Error::AccessDenied(
            "Sandboxed apps can't import a theme".into(),
        ));
    }
    Ok(())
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
            appearance.get_mut().await.0 = published;
            let appearance = appearance.get().await;
            let emitter = SignalEmitter::new(&self.connection, PATH)?;
            appearance.accent_color_changed(&emitter).await?;
            appearance.wallpaper_accent_color_changed(&emitter).await?;
            appearance.pure_black_changed(&emitter).await?;
            appearance.light_colors_changed(&emitter).await?;
            appearance.dark_colors_changed(&emitter).await?;
            appearance.light_terminal_colors_changed(&emitter).await?;
            appearance.dark_terminal_colors_changed(&emitter).await?;
            appearance.app_icons_changed(&emitter).await?;
            appearance.wallpaper_chroma_changed(&emitter).await
        });
        if let Err(error) = announced {
            eprintln!("wallpaper: the colours weren't announced: {error}");
        }
    }
}
