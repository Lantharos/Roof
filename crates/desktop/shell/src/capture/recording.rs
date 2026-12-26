use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

use async_channel::Receiver;
use feeds::outbox::Outbox;
use futures_lite::{StreamExt, future};
use i18n::t;
use serde_json::json;
use zbus::{Connection, Variant, fdo, proxy};

use super::notify::Notifications;
use crate::L10N;
use crate::osd::{Chime, Sound};

const NO_REPLY: &str = "org.freedesktop.DBus.Error.NoReply";
const OUT_OF_SPACE: &str = "com.lantharos.Roof.Screencast.Error.OutOfDiskSpace";
const FILE_REMOVED: &str = "com.lantharos.Roof.Screencast.Error.FileRemoved";
const WRITE_FAILED: &str = "com.lantharos.Roof.Screencast.Error.WriteFailed";
const SERVICE: &str = "com.lantharos.Roof.Screencast";
const STARTUP_RETRIES: usize = 2;

#[proxy(
    interface = "com.lantharos.Roof.Screencast",
    default_service = "com.lantharos.Roof.Screencast",
    default_path = "/com/lantharos/Roof/Screencast"
)]
trait Screencast {
    #[allow(clippy::too_many_arguments)]
    fn screencast_area(
        &self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        file_template: &str,
        options: HashMap<&str, Variant<'_>>,
    ) -> zbus::Result<(bool, String)>;

    fn stop_screencast(&self) -> zbus::Result<bool>;

    #[zbus(signal)]
    fn error(&self, name: String, message: String) -> zbus::Result<()>;
}

pub(crate) struct Wanted {
    pub(crate) output: String,
    pub(crate) rect: [i32; 4],
    pub(crate) pointer: bool,
}

pub(crate) enum Asked {
    Record(Wanted),
    Stop,
}

enum Failure {
    Startup,
    Recording(String),
    Crashed,
}

fn template() -> String {
    let file = t!(L10N, "screenshot-screencast-file", date = "%d", time = "%t");
    format!("{}/{file}", t!(L10N, "screenshot-screencasts-folder"))
}

async fn start(screencast: &ScreencastProxy<'_>, wanted: &Wanted) -> zbus::Result<String> {
    let [x, y, width, height] = wanted.rect;
    let options = HashMap::from([
        ("draw-cursor", Variant::from(wanted.pointer)),
        ("output", Variant::from(wanted.output.as_str())),
    ]);
    let mut tries = 0;
    loop {
        match screencast
            .screencast_area(x, y, width, height, &template(), options.clone())
            .await
        {
            Err(zbus::Error::MethodError(name, _, _))
                if name.as_str() == NO_REPLY && tries < STARTUP_RETRIES =>
            {
                tries += 1
            }
            Err(error) => return Err(error),
            Ok((_, path)) => return Ok(path),
        }
    }
}

pub(crate) fn serve(
    asked: &Receiver<Asked>,
    outbox: &Outbox,
    sound: &Sender<Sound>,
    notifications: Option<&Notifications>,
) -> zbus::Result<()> {
    let publish =
        |recording: bool| outbox.send("screenshot-recording", json!(recording).to_string());
    let chime = |name| {
        let _ = sound.send(Sound::Chime(Chime::named(name)));
    };
    let announce = |title: String, body: String, file: Option<PathBuf>| {
        if let Some(notifications) = notifications {
            let _ = zbus::block_on(notifications.recorded(title, body, file));
        }
    };
    while let Ok(wanted) = asked.recv_blocking() {
        let Asked::Record(wanted) = wanted else {
            continue;
        };
        let bus = zbus::block_on(Connection::session())?;
        let screencast = zbus::block_on(ScreencastProxy::new(&bus))?;
        publish(true);
        let mut path = None;
        let started = zbus::block_on(start(&screencast, &wanted));
        let failure = match started {
            Ok(started) => {
                path = Some(PathBuf::from(started));
                chime("recording-started");
                zbus::block_on(follow(&bus, &screencast, asked))
            }
            Err(error) => {
                eprintln!("shell: the screen recording can't start: {error}");
                Some(Failure::Startup)
            }
        };
        publish(false);
        match failure {
            None => {
                chime("recording-stopped");
                let body = t!(L10N, "screenshot-screencast-view");
                announce(t!(L10N, "screenshot-screencast-recorded"), body, path);
            }
            Some(failure) => {
                let (title, body, keeps) = described(&failure);
                let file = path.filter(|_| keeps);
                let body = body.unwrap_or_else(|| {
                    if file.is_some() {
                        t!(L10N, "screenshot-screencast-view")
                    } else {
                        String::new()
                    }
                });
                announce(title, body, file);
            }
        }
    }
    Ok(())
}

async fn follow(
    bus: &Connection,
    screencast: &ScreencastProxy<'_>,
    asked: &Receiver<Asked>,
) -> Option<Failure> {
    let errors = async {
        let mut errors = screencast.receive_error().await.ok()?;
        let error = errors.next().await?;
        Some(Failure::Recording(error.args().ok()?.name))
    };
    let crashed = async {
        let names = fdo::DBusProxy::new(bus).await.ok()?;
        let mut changes = names
            .receive_name_owner_changed_with_args(&[(0, SERVICE)])
            .await
            .ok()?;
        while let Some(change) = changes.next().await {
            if change.args().is_ok_and(|args| args.new_owner().is_none()) {
                return Some(Failure::Crashed);
            }
        }
        None
    };
    let stopped = async {
        while !matches!(asked.recv().await.ok()?, Asked::Stop) {}
        match screencast.stop_screencast().await {
            Ok(_) => None,
            Err(zbus::Error::MethodError(name, _, _)) => Some(Failure::Recording(name.to_string())),
            Err(_) => Some(Failure::Crashed),
        }
    };
    future::or(stopped, future::or(errors, crashed)).await
}

fn described(failure: &Failure) -> (String, Option<String>, bool) {
    match failure {
        Failure::Startup => (t!(L10N, "screenshot-screencast-start-failed"), None, false),
        Failure::Crashed => (t!(L10N, "screenshot-screencast-try-again"), None, true),
        Failure::Recording(name) => match name.as_str() {
            OUT_OF_SPACE => (t!(L10N, "screenshot-screencast-out-of-space"), None, true),
            FILE_REMOVED => (
                t!(L10N, "screenshot-screencast-stopped"),
                Some(t!(L10N, "screenshot-screencast-file-removed")),
                false,
            ),
            WRITE_FAILED => (
                t!(L10N, "screenshot-screencast-failed"),
                Some(t!(L10N, "screenshot-screencast-write-failed")),
                false,
            ),
            _ => (t!(L10N, "screenshot-screencast-failed"), None, true),
        },
    }
}
