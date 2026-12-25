use super::{Desktop, NOTICES, follow_name, glib, open};
use crate::L10N;
use gio::prelude::*;
use i18n::t;
use std::{cell::RefCell, rc::Rc};

const NM: &str = "org.freedesktop.NetworkManager";
const PATH: &str = "/org/freedesktop/NetworkManager";

pub(super) fn watch(desk: &Desktop) -> Option<[gio::SignalSubscription; 3]> {
    let system = gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE).ok()?;
    let desk = desk.clone();
    let previous = Rc::new(RefCell::new((String::new(), 0)));
    let forget = {
        let (desk, previous) = (desk.clone(), previous.clone());
        move || desk.close(previous.take().1)
    };
    let (session, bus) = (desk.bus.clone(), system.clone());
    let refresh = Rc::new(move || {
        let desk = desk.clone();
        let previous = previous.clone();
        let bus = bus.clone();
        glib::spawn_future_local(async move {
            let Some(properties) = properties(&bus, PATH, NM).await else {
                return;
            };
            let value = |key: &str| {
                properties
                    .get(key)
                    .and_then(|v| v.str())
                    .unwrap_or_default()
            };
            let path = value("PrimaryConnection");
            let active = properties.get("Connectivity").and_then(|v| v.get::<u32>()) == Some(2)
                && path.len() > 1;
            let current = if active { path } else { "" };
            if current == previous.borrow().0 {
                return;
            }
            let (_, old) = previous.replace((current.to_string(), 0));
            desk.close(old);
            if !active {
                return;
            }
            let Some(connection) = self::properties(
                &bus,
                path,
                "org.freedesktop.NetworkManager.Connection.Active",
            )
            .await
            else {
                return;
            };
            let name = connection
                .get("Id")
                .and_then(|v| v.str())
                .unwrap_or_default();
            let uri = value("ConnectivityCheckUri");
            let encode = |s: &str| glib::Uri::escape_string(s, None, false);
            let link = format!("luft-signin:?network={}&url={}", encode(name), encode(uri));
            let title = t!(L10N, "network-menu-sign-in");
            let id = desk
                .notify(
                    0,
                    "network-wireless",
                    title.clone(),
                    name.into(),
                    vec![(title, Box::new(move || open(&link)))],
                )
                .await;
            if previous.borrow().0 != current {
                desk.close(id);
            } else if id == 0 {
                previous.take();
            } else {
                previous.borrow_mut().1 = id;
            }
        });
    });
    refresh();
    let announce = refresh.clone();
    let notices = follow_name(&session, NOTICES, move |running| {
        if running {
            announce();
        }
    });
    let start = refresh.clone();
    let manager = follow_name(&system, NM, move |running| {
        if running {
            start();
        } else {
            forget();
        }
    });
    let changes = system.subscribe_to_signal(
        Some(NM),
        Some("org.freedesktop.DBus.Properties"),
        Some("PropertiesChanged"),
        Some(PATH),
        Some(NM),
        gio::DBusSignalFlags::NONE,
        move |event| {
            let changes = event.parameters.child_get::<super::Fields>(1);
            if changes.contains_key("Connectivity") || changes.contains_key("PrimaryConnection") {
                refresh();
            }
        },
    );
    Some([notices, manager, changes])
}

async fn properties(bus: &gio::DBusConnection, path: &str, name: &str) -> Option<super::Fields> {
    let answer = bus
        .call_future(
            Some(NM),
            path,
            "org.freedesktop.DBus.Properties",
            "GetAll",
            Some(&(name,).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            -1,
        )
        .await
        .ok()?;
    Some(answer.child_get(0))
}
