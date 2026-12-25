use std::collections::HashMap;

use serde_json::{Value, json};
use status::bus::tell;
use status::signals::Signals;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, OwnedVariant};

use super::super::picture;
use super::icon;
use super::item::Item;

const MENU: &str = "com.canonical.dbusmenu";
pub(super) const ROOT: i32 = 0;

type Layout = (i32, HashMap<String, OwnedVariant>, Vec<OwnedVariant>);

#[derive(Clone)]
pub(super) struct Menu {
    connection: Connection,
    pub(super) id: String,
    bus: String,
    path: String,
}

impl Menu {
    pub(super) fn of(connection: &Connection, item: Item) -> Option<Self> {
        Some(Self {
            connection: connection.clone(),
            id: item.id(),
            path: item.menu?,
            bus: item.bus,
        })
    }

    pub(super) async fn follow(&self) -> zbus::Result<Signals> {
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(self.bus.as_str())
            .path(self.path.as_str())
            .interface(MENU)
            .build()?;
        Signals::follow(&self.connection, [rule]).await
    }

    pub(super) async fn load(&self) -> Vec<Value> {
        self.call("GetLayout", &(ROOT, -1i32, Vec::<String>::new()))
            .await
            .and_then(|reply| reply.body().deserialize::<(u32, Layout)>())
            .map(|(_, (_, _, children))| entries(children))
            .unwrap_or_default()
    }

    pub(super) async fn about_to_show(&self, entry: i32) -> bool {
        self.call("AboutToShow", &(entry,))
            .await
            .and_then(|reply| reply.body().deserialize::<bool>())
            .unwrap_or(false)
    }

    pub(super) async fn event(&self, entry: i32, event: &str) {
        let body = (entry, event, zbus::Variant::from(0i32), 0u32);
        tell(
            &self.connection,
            &self.bus,
            &self.path,
            MENU,
            "Event",
            &body,
        )
        .await;
    }

    async fn call<B>(&self, method: &str, body: &B) -> zbus::Result<Message>
    where
        B: serde::Serialize + zbus::DynamicType,
    {
        self.connection
            .call_method(
                Some(self.bus.as_str()),
                self.path.as_str(),
                Some(MENU),
                method,
                body,
            )
            .await
    }
}

fn entries(children: Vec<OwnedVariant>) -> Vec<Value> {
    let flat: Vec<Value> = children
        .into_iter()
        .filter_map(|child| Layout::try_from(child).ok())
        .filter_map(entry)
        .collect();
    flat.iter()
        .enumerate()
        .filter(|&(index, value)| {
            !separator(value) || index > 0 && index + 1 < flat.len() && !separator(&flat[index - 1])
        })
        .map(|(_, value)| value.clone())
        .collect()
}

fn separator(value: &Value) -> bool {
    value["separator"] == true
}

fn entry((id, mut properties, children): Layout) -> Option<Value> {
    let mut take = |key: &str| properties.remove(key);
    let text = |value: Option<OwnedVariant>| {
        value
            .and_then(|value| String::try_from(value).ok())
            .unwrap_or_default()
    };
    let flag = |value: Option<OwnedVariant>, fallback: bool| {
        value
            .and_then(|value| bool::try_from(value).ok())
            .unwrap_or(fallback)
    };
    if !flag(take("visible"), true) {
        return None;
    }
    let label = strip_mnemonics(&text(take("label")));
    if text(take("type")) == "separator" || label.is_empty() {
        return Some(json!({ "separator": true }));
    }
    let icon = adler::find_icon(&text(take("icon-name")), None).or_else(|| {
        take("icon-data")
            .and_then(|value| Vec::<u8>::try_from(value).ok())
            .filter(|bytes| !bytes.is_empty())
            .and_then(|bytes| picture::store_png(&bytes))
    });
    let icon = icon.map_or(Value::Null, |path| icon::describe(&path));
    let submenu = text(take("children-display")) == "submenu" && !children.is_empty();
    let toggle = text(take("toggle-type"));
    let checked = (toggle == "checkmark" || toggle == "radio").then(|| {
        take("toggle-state")
            .and_then(|value| i32::try_from(value).ok())
            .is_some_and(|state| state == 1)
    });
    Some(json!({
        "id": id,
        "label": label,
        "enabled": flag(take("enabled"), true),
        "icon": icon,
        "checked": checked,
        "children": submenu.then(|| entries(children)),
    }))
}

fn strip_mnemonics(label: &str) -> String {
    label
        .replace("__", "\0")
        .replace('_', "")
        .replace('\0', "_")
}
