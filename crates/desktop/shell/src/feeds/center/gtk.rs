use i18n::t;
use std::collections::HashMap;
use std::os::fd::AsRawFd;
use std::sync::Arc;

use luft_identity::caller::refuse_sandboxed;
use zbus::{Connection, OwnedVariant, Variant, fdo, interface, message::Header};

use super::{
    Command,
    daemon::{self, Notifications},
};
const NAME: &str = "org.gtk.Notifications";
const PATH: &str = "/org/gtk/Notifications";
pub(super) type Fields = HashMap<String, OwnedVariant>;

pub(super) struct Notice {
    pub(super) app: String,
    pub(super) key: String,
    pub(super) fields: Fields,
    _audio: Option<zbus::Fd<'static>>,
    actions: HashMap<String, (String, Vec<OwnedVariant>)>,
}

impl Notice {
    pub(super) async fn invoke(&self, bus: &Connection, key: &str, token: Option<String>) {
        let path = format!("/{}", self.app.replace('.', "/").replace('-', "_"));
        let mut platform = HashMap::new();
        if let Some(id) = token {
            platform.insert("activation-token", Variant::from(id.clone()));
            platform.insert("desktop-startup-id", Variant::from(id));
        }
        let app = Some(self.app.as_str());
        let interface = Some("org.freedesktop.Application");
        if let Some((action, args)) = self.actions.get(key) {
            if let Some(local) = action.strip_prefix("app.") {
                let _ = bus
                    .call_method(
                        app,
                        path.as_str(),
                        interface,
                        "ActivateAction",
                        &(local, args, platform),
                    )
                    .await;
            } else {
                let _ = bus
                    .emit_signal(
                        None::<()>,
                        PATH,
                        NAME,
                        "ActionInvoked",
                        &(&self.app, &self.key, action, args, platform),
                    )
                    .await;
            }
        } else if key == "default" {
            let _ = bus
                .call_method(app, path.as_str(), interface, "Activate", &(platform,))
                .await;
        }
    }
}

pub(super) async fn serve(bus: &Connection, notifications: Notifications) -> zbus::Result<()> {
    bus.object_server().at(PATH, Gtk(notifications)).await?;
    bus.request_name(NAME).await?;
    Ok(())
}

fn text(fields: &Fields, key: &str) -> Option<String> {
    fields
        .get(key)?
        .try_into()
        .ok()
        .map(|s: &str| s.to_string())
}

struct Gtk(Notifications);

#[interface(name = "org.gtk.Notifications")]
impl Gtk {
    async fn add_notification(
        &self,
        app: String,
        key: String,
        values: Fields,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> fdo::Result<()> {
        refuse_sandboxed(bus, &header).await?;
        let entry = entry(app.clone(), key.clone(), values)?;
        let _ = self.0.commands.send(Command::Register(app.clone()));
        let mut store = self.0.store.lock().expect("never poisoned");
        let existing = store.gtk_id(&app, &key).unwrap_or_default();
        store.put(existing, entry);
        self.0.publish(&store);
        Ok(())
    }

    async fn remove_notification(
        &self,
        app: String,
        key: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> fdo::Result<()> {
        refuse_sandboxed(bus, &header).await?;
        let mut store = self.0.store.lock().expect("never poisoned");
        if let Some(id) = store.gtk_id(&app, &key) {
            store.remove(id);
            self.0.publish(&store);
        }
        Ok(())
    }
}

fn icon(value: OwnedVariant) -> Option<std::path::PathBuf> {
    let (kind, v) = <(String, OwnedVariant)>::try_from(value).ok()?;
    match kind.as_str() {
        "themed" => Vec::<String>::try_from(v)
            .ok()?
            .iter()
            .find_map(|name| adler::find_icon(name, None)),
        "bytes" => super::super::picture::store_png(&Vec::<u8>::try_from(v).ok()?),
        _ => None,
    }
}

pub(super) fn entry(
    app: String,
    key: String,
    mut values: Fields,
) -> fdo::Result<super::store::Entry> {
    let sound = values.remove("sound");
    let fields = values.clone();
    let Some(found) = adler_apps::find_app(&app).filter(|_| gio::Application::id_is_valid(&app))
    else {
        return Err(fdo::Error::InvalidArgs(t!(
            crate::L10N,
            "notification-app-unknown"
        )));
    };
    let title = text(&values, "title")
        .ok_or_else(|| fdo::Error::InvalidArgs(t!(crate::L10N, "notification-title-needed")))?;
    let body = text(&values, "body").unwrap_or_default();
    let urgency = match text(&values, "priority").as_deref() {
        Some("urgent" | "high") => daemon::CRITICAL,
        Some("low") => daemon::LOW,
        None if values.get("urgent").and_then(|v| bool::try_from(v).ok()) == Some(true) => {
            daemon::CRITICAL
        }
        _ => 1,
    };
    let mut hints = HashMap::from([
        ("urgency".into(), OwnedVariant::from(urgency)),
        (
            "desktop-entry".into(),
            OwnedVariant::try_from(Variant::from(app.clone())).unwrap(),
        ),
    ]);
    if sound.as_ref().and_then(|v| <&str>::try_from(v).ok()) == Some("silent") {
        hints.insert("suppress-sound".into(), OwnedVariant::from(true));
    }
    let audio = sound
        .and_then(|v| <(String, OwnedVariant)>::try_from(v).ok())
        .filter(|(kind, _)| kind == "file")
        .and_then(|(_, value)| zbus::Fd::try_from(value).ok());
    if let Some(file) = audio.as_ref() {
        let path = format!("/proc/self/fd/{}", file.as_raw_fd());
        if std::fs::metadata(&path).is_ok_and(|meta| meta.is_file()) {
            hints.insert(
                "sound-file".into(),
                OwnedVariant::try_from(Variant::from(path)).unwrap(),
            );
        }
    }
    let mut actions = HashMap::new();
    let mut labels = vec!["default".to_string(), String::new()];
    if let Some(action) = text(&values, "default-action") {
        actions.insert(
            "default".into(),
            (
                action,
                values.remove("default-action-target").into_iter().collect(),
            ),
        );
    }
    if let Some(buttons) = values.remove("buttons") {
        let buttons = Vec::<Fields>::try_from(buttons).map_err(|_| {
            fdo::Error::InvalidArgs(t!(crate::L10N, "notification-invalid-buttons"))
        })?;
        for (i, mut button) in buttons.into_iter().enumerate() {
            if let (Some(label), Some(action)) = (text(&button, "label"), text(&button, "action")) {
                let id = i.to_string();
                actions.insert(
                    id.clone(),
                    (action, button.remove("target").into_iter().collect()),
                );
                labels.extend([id, label]);
            }
        }
    }
    let mut entry = daemon::entry(app.clone(), found.name, "", title, "", &labels, &hints);
    entry.body = body;
    entry.icon = values.remove("icon").and_then(icon).or(found.icon);

    entry.gtk = Some(Arc::new(Notice {
        app,
        key,
        actions,
        fields,
        _audio: audio,
    }));
    Ok(entry)
}
