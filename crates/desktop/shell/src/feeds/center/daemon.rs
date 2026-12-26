use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use async_channel::Sender;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, interface};
use zbus::{OwnedVariant, Variant};

use super::super::picture;
use super::Command;
use super::markup;
use super::store::{Entry, Reply, Store};
use feeds::Notifier;

pub(super) const PATH: &str = "/org/freedesktop/Notifications";
pub(super) const LOW: u8 = 0;
const NORMAL: u8 = 1;
pub(super) const CRITICAL: u8 = 2;

pub(super) enum Closed {
    Expired = 1,
    Dismissed = 2,
    ByApp = 3,
}

type ImageData = (i32, i32, i32, bool, i32, i32, Vec<u8>);

#[derive(Clone)]
pub(super) struct Notifications {
    pub(super) store: Arc<Mutex<Store>>,
    pub(super) notifier: Notifier,
    pub(super) commands: Sender<Command>,
}

impl Notifications {
    pub(super) fn publish(&self, store: &Store) {
        self.notifier.publish("notifications", store.json());
        let _ = self.commands.try_send(Command::Changed);
    }

    pub(super) async fn close(&self, connection: &Connection, id: u32, reason: Closed) {
        let removed = {
            let mut store = self.store.lock().expect("never poisoned");
            let removed = store.remove(id);
            self.publish(&store);
            removed
        };
        if let Some(entry) = removed
            && entry.gtk.is_none()
            && let Some(emitter) = destination(connection, &entry.sender)
        {
            let _ = Self::notification_closed(&emitter, id, reason as u32).await;
        }
    }
}

pub(super) fn destination<'a>(
    connection: &Connection,
    sender: &'a str,
) -> Option<SignalEmitter<'a>> {
    Some(
        SignalEmitter::new(connection, PATH)
            .expect("valid notification path")
            .set_destination(sender.try_into().ok()?),
    )
}

#[cfg_attr(test, luft_dbus_macros::introspect)]
#[interface(name = "org.freedesktop.Notifications")]
impl Notifications {
    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        mut hints: HashMap<String, OwnedVariant>,
        _expire_timeout: i32,
    ) -> u32 {
        let is_file_ref = |value: &str| value.starts_with('/') || value.starts_with("file://");
        let has_file_hint = hints.contains_key("sound-file")
            || is_file_ref(&app_icon)
            || ["image-path", "image_path"].iter().any(|key| {
                hints
                    .get(*key)
                    .and_then(|value| String::try_from(value.clone()).ok())
                    .is_some_and(|value| is_file_ref(&value))
            });
        let mut app_icon = app_icon;
        if has_file_hint
            && luft_identity::caller::refuse_sandboxed(connection, &header)
                .await
                .is_err()
        {
            hints.remove("sound-file");
            if is_file_ref(&app_icon) {
                app_icon.clear();
            }
            for key in ["image-path", "image_path"] {
                if hints
                    .get(key)
                    .and_then(|value| String::try_from(value.clone()).ok())
                    .is_some_and(|value| is_file_ref(&value))
                {
                    hints.remove(key);
                }
            }
        }
        let pid = match header.sender() {
            Some(name) => process_of(connection, name).await,
            None => None,
        };
        let sender = header
            .sender()
            .map(|name| name.to_string())
            .unwrap_or_default();
        let entry = Entry {
            pid,
            ..entry(
                sender, app_name, &app_icon, summary, &body, &actions, &hints,
            )
        };
        if hints.contains_key("desktop-entry") && !entry.app.contains('/') {
            let _ = self.commands.try_send(Command::Register(entry.app.clone()));
        }
        let mut store = self.store.lock().expect("never poisoned");
        let id = store.put(replaces_id, entry);
        self.publish(&store);
        id
    }

    async fn close_notification(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        id: u32,
    ) {
        let sender = header.sender().map(|name| name.as_str());
        let owned = self
            .store
            .lock()
            .expect("never poisoned")
            .get(id)
            .is_some_and(|entry| Some(entry.sender.as_str()) == sender);
        if owned {
            self.close(connection, id, Closed::ByApp).await;
        }
    }

    #[zbus(signal)]
    pub(super) async fn action_invoked(
        emitter: &SignalEmitter<'_>,
        id: u32,
        action_key: &str,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn notification_closed(
        emitter: &SignalEmitter<'_>,
        id: u32,
        reason: u32,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    pub(super) async fn activation_token(
        emitter: &SignalEmitter<'_>,
        id: u32,
        token: &str,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    pub(super) async fn notification_replied(
        emitter: &SignalEmitter<'_>,
        id: u32,
        text: &str,
    ) -> zbus::Result<()>;

    fn get_capabilities(&self) -> Vec<&'static str> {
        vec![
            "actions",
            "body",
            "body-markup",
            "icon-static",
            "inline-reply",
            "persistence",
        ]
    }

    fn get_server_information(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        ("Roof", "Lantharos", env!("CARGO_PKG_VERSION"), "1.2")
    }
}

pub(super) fn entry(
    sender: String,
    app_name: String,
    app_icon: &str,
    summary: String,
    body: &str,
    actions: &[String],
    hints: &HashMap<String, OwnedVariant>,
) -> Entry {
    let text = |key: &str| {
        hints
            .get(key)
            .and_then(|value| String::try_from(value.clone()).ok())
    };
    let flag = |key: &str| {
        hints
            .get(key)
            .is_some_and(|value| bool::try_from(value).unwrap_or(false))
    };
    let pairs: Vec<(String, String)> = actions
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[key, label]| (key.clone(), label.clone()))
        .collect();
    let reply = pairs
        .iter()
        .find(|(key, _)| key == "inline-reply")
        .map(|(_, label)| Reply {
            label: label.clone(),
            placeholder: text("x-kde-reply-placeholder-text").unwrap_or_default(),
        });
    let urgency = hints
        .get("urgency")
        .and_then(|value| u8::try_from(value).ok())
        .unwrap_or(NORMAL);
    let app = text("desktop-entry").unwrap_or_else(|| app_name.clone());
    let requested = text("sound-name")
        .filter(|name| !name.contains('/') && !name.is_empty())
        .or_else(|| {
            let file = text("sound-file")?;
            if file.starts_with("file://") {
                let (path, host) = gstreamer::glib::filename_from_uri(&file).ok()?;
                return host.is_none().then(|| path.to_string_lossy().into_owned());
            }
            file.starts_with('/').then_some(file)
        });
    let policy = settings::Snapshot::current().notification_policy(&app);
    let (sound, fallback_sound) = super::sound::select(
        policy.sound.as_deref(),
        urgency,
        flag("suppress-sound"),
        requested,
    );
    Entry {
        app,
        name: app_name,
        icon: picture_for(app_icon),
        title: summary,
        body: markup::plain(body),
        image: image(hints).or_else(|| {
            ["image-path", "image_path"]
                .iter()
                .find_map(|key| picture_for(&text(key)?))
        }),
        urgency,
        sound,
        fallback_sound,
        policy,
        pid: None,
        resident: flag("resident"),
        transient: flag("transient"),
        activatable: pairs.iter().any(|(key, _)| key == "default"),
        actions: pairs
            .into_iter()
            .filter(|(key, _)| key != "default" && key != "inline-reply")
            .collect(),
        reply,
        gtk: None,
        sender,
    }
}

async fn process_of(connection: &Connection, name: &zbus::names::UniqueName<'_>) -> Option<u32> {
    zbus::fdo::DBusProxy::new(connection)
        .await
        .ok()?
        .get_connection_unix_process_id(name.clone().into())
        .await
        .ok()
}

fn picture_for(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let path = name.strip_prefix("file://").unwrap_or(name);
    if path.starts_with('/') {
        return Some(PathBuf::from(path));
    }
    adler::find_icon(name, None)
}

fn image(hints: &HashMap<String, OwnedVariant>) -> Option<PathBuf> {
    let value = ["image-data", "image_data", "icon_data"]
        .iter()
        .find_map(|key| hints.get(*key))?;
    let (width, height, stride, alpha, _, channels, data) =
        ImageData::try_from(Variant::try_from(value).ok()?).ok()?;
    let (width, height, stride, channels) = (
        usize::try_from(width).ok()?,
        usize::try_from(height).ok()?,
        usize::try_from(stride).ok()?,
        usize::try_from(channels).ok()?,
    );
    if !(1..=1024).contains(&width) || !(1..=1024).contains(&height) || !(3..=4).contains(&channels)
    {
        return None;
    }
    let row_bytes = width.checked_mul(channels)?;
    if stride < row_bytes {
        return None;
    }
    let needed = stride.checked_mul(height - 1)?.checked_add(row_bytes)?;
    if data.len() < needed {
        return None;
    }
    let mut rgba = Vec::with_capacity(width * height * 4);
    for row in 0..height {
        let start = row * stride;
        let line = &data[start..start + row_bytes];
        for pixel in line.chunks_exact(channels) {
            rgba.extend_from_slice(&[
                pixel[0],
                pixel[1],
                pixel[2],
                if alpha && channels > 3 { pixel[3] } else { 255 },
            ]);
        }
    }
    picture::store_rgba(width as u32, height as u32, &rgba)
}
