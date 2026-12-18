use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use futures_lite::StreamExt;
use i18n::t;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, Variant};

use crate::L10N;

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const ICON: &str = "screenshooter-symbolic";
const OPEN: &str = "default";
const SHOW: &str = "show";
const FILES: &str = "org.freedesktop.FileManager1";
const FILES_PATH: &str = "/org/freedesktop/FileManager1";

#[derive(Clone)]
pub(crate) struct Notifications {
    bus: Connection,
    saved: Arc<Mutex<HashMap<u32, PathBuf>>>,
}

impl Notifications {
    pub(crate) async fn follow() -> zbus::Result<Self> {
        let notifications = Self {
            bus: Connection::session().await?,
            saved: Arc::default(),
        };
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(NAME)
            .interface(NAME)
            .path(PATH)
            .build()?;
        let mut signals = MessageStream::for_match_rule(rule, &notifications.bus, None).await?;
        let following = notifications.clone();
        std::thread::Builder::new()
            .name("shell-capture-notices".into())
            .spawn(move || {
                zbus::block_on(async {
                    while let Some(Ok(signal)) = signals.next().await {
                        following.heard(&signal).await;
                    }
                });
            })?;
        Ok(notifications)
    }

    async fn heard(&self, signal: &zbus::Message) {
        let header = signal.header();
        match header.member().map(|member| member.as_str()) {
            Some("ActionInvoked") => {
                let Ok((id, action)) = signal.body().deserialize::<(u32, String)>() else {
                    return;
                };
                let file = self.saved().get(&id).cloned();
                match (file, action.as_str()) {
                    (Some(file), OPEN) => open(&file),
                    (Some(file), SHOW) => self.show(&file).await,
                    _ => {}
                }
            }
            Some("NotificationClosed") => {
                if let Ok((id, _)) = signal.body().deserialize::<(u32, u32)>() {
                    self.saved().remove(&id);
                }
            }
            _ => {}
        }
    }

    fn saved(&self) -> std::sync::MutexGuard<'_, HashMap<u32, PathBuf>> {
        self.saved.lock().expect("never poisoned")
    }

    async fn show(&self, file: &Path) {
        let uri = format!("file://{}", file.display());
        let shown = self
            .bus
            .call_method(
                Some(FILES),
                FILES_PATH,
                Some(FILES),
                "ShowItems",
                &(vec![uri], ""),
            )
            .await;
        if shown.is_err() {
            open(file.parent().unwrap_or(file));
        }
    }

    pub(crate) async fn captured(&self, file: Option<&Path>, thumbnail: &Path) -> zbus::Result<()> {
        let title = t!(L10N, "screenshot-captured");
        let body = t!(L10N, "screenshot-captured-body");
        self.notify(title, body, file, Some(thumbnail)).await
    }

    pub(crate) async fn recorded(
        &self,
        title: String,
        body: String,
        file: Option<PathBuf>,
    ) -> zbus::Result<()> {
        self.notify(title, body, file.as_deref(), None).await
    }

    async fn notify(
        &self,
        title: String,
        body: String,
        file: Option<&Path>,
        thumbnail: Option<&Path>,
    ) -> zbus::Result<()> {
        let actions = match file {
            Some(_) => vec![
                OPEN.to_owned(),
                String::new(),
                SHOW.to_owned(),
                t!(L10N, "screenshot-show-in-rover"),
            ],
            None => Vec::new(),
        };
        let mut hints = HashMap::from([("transient", Variant::from(true))]);
        if let Some(thumbnail) = thumbnail {
            hints.insert(
                "image-path",
                Variant::from(thumbnail.to_string_lossy().into_owned()),
            );
        }
        let reply = self
            .bus
            .call_method(
                Some(NAME),
                PATH,
                Some(NAME),
                "Notify",
                &(
                    t!(L10N, "screenshot-source"),
                    0u32,
                    ICON,
                    title,
                    body,
                    actions,
                    hints,
                    -1i32,
                ),
            )
            .await?;
        if let Some(file) = file {
            let id: u32 = reply.body().deserialize()?;
            self.saved().insert(id, file.to_owned());
        }
        Ok(())
    }
}

fn open(file: &Path) {
    if let Ok(mut opener) = Command::new("xdg-open")
        .envs(::feeds::app_display())
        .arg(file)
        .spawn()
    {
        std::thread::spawn(move || opener.wait());
    }
}
