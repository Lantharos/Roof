use super::Window;
use async_io::Timer;
use atspi::{
    CoordType, ObjectRefOwned, Role, State,
    proxy::{
        accessible::{AccessibleProxy, ObjectRefExt},
        proxy_ext::ProxyExt,
    },
    zbus::{Connection, fdo::DBusProxy, proxy::CacheProperties},
};
use futures_lite::future;
use serde_json::json;
use std::{
    collections::{HashSet, VecDeque},
    time::Duration,
};

pub(super) async fn inspect(session: &zbus::Connection, window: &Window, scale: f64) -> String {
    future::or(snapshot(session, window, scale), async {
        Timer::after(Duration::from_millis(550)).await;
        None
    })
    .await
    .unwrap_or_else(|| "[]".into())
}

async fn snapshot(session: &zbus::Connection, window: &Window, scale: f64) -> Option<String> {
    let address: String = session
        .call_method(
            Some("org.a11y.Bus"),
            "/org/a11y/bus",
            Some("org.a11y.Bus"),
            "GetAddress",
            &(),
        )
        .await
        .ok()?
        .body()
        .deserialize()
        .ok()?;
    let bus = atspi::zbus::connection::Builder::address(address.as_str())
        .ok()?
        .build()
        .await
        .ok()?;
    let registry = AccessibleProxy::builder(&bus)
        .destination("org.a11y.atspi.Registry")
        .ok()?
        .cache_properties(CacheProperties::No)
        .build()
        .await
        .ok()?;
    let dbus = DBusProxy::new(&bus).await.ok()?;
    let mut root = None;
    for app in registry.get_children().await.ok()? {
        let Some(name) = app.name() else { continue };
        if dbus
            .get_connection_unix_process_id(name.clone().into())
            .await
            .ok()
            != Some(window.pid)
        {
            continue;
        }
        let application = app.as_accessible_proxy(&bus).await.ok()?;
        for child in application.get_children().await.ok()? {
            if child.name() != app.name() {
                continue;
            }
            let accessible = child.as_accessible_proxy(&bus).await.ok()?;
            if accessible.name().await.ok()?.trim() == window.title.trim() {
                if root.is_some() {
                    return None;
                }
                root = Some(child);
            }
        }
    }
    read_window(&bus, root?, scale).await
}

async fn read_window(bus: &Connection, root: ObjectRefOwned, scale: f64) -> Option<String> {
    let mut pending = VecDeque::from([(root.clone(), None::<String>)]);
    let mut seen = HashSet::new();
    let mut nodes = Vec::new();
    while let Some((item, parent)) = pending.pop_front() {
        if seen.len() >= 128 {
            break;
        }
        if item.name() != root.name() || !seen.insert(item.path_as_str().to_owned()) {
            continue;
        }
        let node = item.as_accessible_proxy(bus).await.ok()?;
        let state = node.get_state().await.ok()?;
        if state.contains(State::Defunct) || (item != root && !state.contains(State::Visible)) {
            continue;
        }
        let role = node.get_role().await.ok()?;
        if role == Role::PasswordText {
            continue;
        }
        let mut ancestor = parent;
        if item != root
            && let Ok(interfaces) = node.proxies().await
            && let Ok(component) = interfaces.component().await
            && let Ok((x, y, w, h)) = component.get_extents(CoordType::Window).await
            && x >= 0
            && y >= 0
            && w > 0
            && h > 0
        {
            let label = node.name().await.ok()?;
            let disabled = !state.contains(State::Sensitive);
            let click = !disabled
                && state.contains(State::Showing)
                && matches!(
                    role,
                    Role::Button
                        | Role::CheckBox
                        | Role::RadioButton
                        | Role::ToggleButton
                        | Role::MenuItem
                        | Role::Link
                )
                && interfaces.action().await.is_ok();
            if click || !label.is_empty() {
                let id = item.path_as_str().to_string();
                nodes.push(json!({"id":id,"parent":ancestor,"role":format!("{role:?}"),"text":label.chars().take(1024).collect::<String>(),"disabled":disabled,"click":click,"bounds":([x,y,w,h].map(|n|f64::from(n)*scale))}));
                ancestor = Some(id);
            }
        }
        if !state.contains(State::ManagesDescendants) {
            let limit = 128usize.saturating_sub(pending.len() + seen.len());
            pending.extend(
                node.get_children()
                    .await
                    .ok()?
                    .into_iter()
                    .take(limit)
                    .map(|child| (child, ancestor.clone())),
            );
        }
    }
    (!nodes.is_empty()).then(|| serde_json::Value::Array(nodes).to_string())
}
