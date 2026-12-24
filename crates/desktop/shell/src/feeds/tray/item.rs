use std::collections::HashMap;
use std::os::fd::AsFd;

use luft_identity::caller::{self, Caller};
use serde_json::{Value, json};
use zbus::names::UniqueName;
use zbus::{Connection, OwnedObjectPath, OwnedVariant, fdo};

use super::icon::{self, Pixmap};

pub(super) const ITEM: &str = "org.kde.StatusNotifierItem";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const IBUS_PANEL: &str = "ibus-ui-gtk3";

type ToolTip = (String, Vec<Pixmap>, String, String);

#[derive(Clone)]
pub(super) struct Item {
    pub(super) bus: String,
    pub(super) path: String,
    pub(super) owner: Option<Caller>,
    pub(super) shown: Option<Value>,
    pub(super) menu: Option<String>,
    pub(super) only_menu: bool,
}

impl Item {
    pub(super) fn id(&self) -> String {
        format!("{}{}", self.bus, self.path)
    }
}

async fn identify(connection: &Connection, sender: &UniqueName<'_>) -> Option<Caller> {
    let credentials = fdo::DBusProxy::new(connection)
        .await
        .ok()?
        .get_connection_credentials(sender.to_owned().into())
        .await
        .ok()?;
    Some(caller::sandboxed(credentials.process_fd()?.as_fd()))
}

pub(super) async fn fetch(
    connection: &Connection,
    bus: &str,
    path: &str,
    known_owner: impl FnOnce() -> Option<Caller>,
) -> Option<Item> {
    let reply = connection
        .call_method(Some(bus), path, Some(PROPERTIES), "GetAll", &(ITEM,))
        .await
        .ok()?;
    let mut properties: HashMap<String, OwnedVariant> = reply.body().deserialize().ok()?;
    let mut take = |name: &str| properties.remove(name);
    let text = |value: Option<OwnedVariant>| {
        value
            .and_then(|value| String::try_from(value).ok())
            .unwrap_or_default()
    };
    let pixmaps = |value: Option<OwnedVariant>| {
        value
            .and_then(|value| Vec::<Pixmap>::try_from(value).ok())
            .unwrap_or_default()
    };
    let status = text(take("Status"));
    let theme = text(take("IconThemePath"));
    let attention = (status == "NeedsAttention")
        .then(|| {
            icon::resolve(
                &text(take("AttentionIconName")),
                &theme,
                &pixmaps(take("AttentionIconPixmap")),
            )
        })
        .filter(|found| !found.is_null());
    let mut glyph = attention.unwrap_or_else(|| {
        icon::resolve(
            &text(take("IconName")),
            &theme,
            &pixmaps(take("IconPixmap")),
        )
    });
    let tooltip = take("ToolTip")
        .and_then(|value| ToolTip::try_from(value).ok())
        .map(|(_, _, title, _)| title)
        .unwrap_or_default();
    let identity = text(take("Id"));
    let title = [tooltip, text(take("Title")), identity.clone()]
        .into_iter()
        .find(|title| !title.is_empty())
        .unwrap_or_default();
    let menu = take("Menu")
        .and_then(|value| OwnedObjectPath::try_from(value).ok())
        .map(|path| path.as_str().to_owned())
        .filter(|path| path != "/");
    let only_menu = take("ItemIsMenu")
        .and_then(|value| bool::try_from(value).ok())
        .unwrap_or(false);
    let id = format!("{bus}{path}");
    let visible = status != "Passive" && identity != IBUS_PANEL;
    let mut owner = None;
    if visible && glyph.is_null() {
        owner = known_owner();
        if owner.is_none()
            && let Some(sender) = reply.header().sender()
        {
            owner = identify(connection, sender).await;
        }
        if let Some(Caller::App(app)) = &owner {
            glyph = json!({ "app": app });
        }
    }
    let shown = (visible && !glyph.is_null()).then(|| {
        json!({
            "id": id,
            "title": title,
            "icon": glyph,
            "menu": menu.is_some(),
            "onlyMenu": only_menu,
        })
    });
    Some(Item {
        bus: bus.to_owned(),
        path: path.to_owned(),
        owner,
        shown,
        menu,
        only_menu,
    })
}

pub(super) async fn activate(connection: &Connection, item: &Item) {
    let method = if item.only_menu && item.menu.is_none() {
        "ContextMenu"
    } else {
        "Activate"
    };
    let _ = connection
        .call_method(
            Some(item.bus.as_str()),
            item.path.as_str(),
            Some(ITEM),
            method,
            &(0i32, 0i32),
        )
        .await;
}
