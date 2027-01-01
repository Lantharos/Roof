mod drives;
mod network;
mod post;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::pickers::Copier;
use gio::{
    glib::{self, Variant},
    prelude::*,
};

const NOTICES: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
type Actions = Vec<(String, Box<dyn FnOnce()>)>;
type Fields = HashMap<String, Variant>;
#[derive(Clone)]
struct Desktop {
    bus: gio::DBusConnection,
    actions: Rc<RefCell<HashMap<u32, Actions>>>,
}

pub(crate) fn watch(copier: Copier) -> std::io::Result<()> {
    if std::env::var_os("KESTREL_ONE_APP").is_some() {
        return Ok(());
    }
    std::thread::Builder::new()
        .name("roof-connections".into())
        .spawn(move || {
            let context = glib::MainContext::default();
            let _ = context.with_thread_default(|| {
                let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)
                else {
                    return;
                };
                let desk = Desktop {
                    bus: bus.clone(),
                    actions: Default::default(),
                };
                let actions = desk.actions.clone();
                let _notifications = bus.subscribe_to_signal(
                    Some(NOTICES),
                    Some(NOTICES),
                    None,
                    Some(PATH),
                    None,
                    gio::DBusSignalFlags::NONE,
                    move |signal| match signal.signal_name {
                        "ActionInvoked" => {
                            let (id, key) = signal.parameters.get::<(u32, String)>().unwrap();
                            let choices = actions.borrow_mut().remove(&id);
                            if let Some(mut choices) = choices
                                && let Ok(index) = key.parse::<usize>()
                                && index < choices.len()
                            {
                                choices.swap_remove(index).1();
                            }
                        }
                        "NotificationClosed" => {
                            actions.borrow_mut().remove(&signal.parameters.child_get(0));
                        }
                        _ => {}
                    },
                );
                let _volumes = drives::watch(&desk);
                let _post = post::watch(&desk, copier);
                let _network = network::watch(&desk);
                glib::MainLoop::new(Some(&context), false).run();
            });
        })?;
    Ok(())
}

impl Desktop {
    async fn notify(
        &self,
        id: u32,
        icon: &str,
        title: String,
        body: String,
        choices: Actions,
    ) -> u32 {
        let buttons: Vec<_> = choices
            .iter()
            .enumerate()
            .flat_map(|(i, (label, _))| [i.to_string(), label.clone()])
            .collect();
        let mut hints = Fields::new();
        if id != 0 {
            hints.insert("suppress-sound".into(), true.to_variant());
        }
        let args = (
            "Luft",
            id,
            icon,
            title,
            glib::markup_escape_text(&body).as_str(),
            buttons,
            hints,
            -1i32,
        )
            .to_variant();
        let Ok(result) = self
            .bus
            .call_future(
                Some(NOTICES),
                PATH,
                NOTICES,
                "Notify",
                Some(&args),
                None,
                gio::DBusCallFlags::NONE,
                -1,
            )
            .await
        else {
            return 0;
        };
        let id = result.child_get::<u32>(0);
        if choices.is_empty() {
            self.actions.borrow_mut().remove(&id);
        } else {
            self.actions.borrow_mut().insert(id, choices);
        }
        id
    }
    fn close(&self, id: u32) {
        if id == 0 {
            return;
        }
        self.actions.borrow_mut().remove(&id);
        self.bus.call(
            Some(NOTICES),
            PATH,
            NOTICES,
            "CloseNotification",
            Some(&(id,).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            -1,
            gio::Cancellable::NONE,
            |_| {},
        );
    }
}

/// Tells whether a service is there each time it starts or goes.
fn follow_name(
    bus: &gio::DBusConnection,
    name: &str,
    changed: impl Fn(bool) + 'static,
) -> gio::SignalSubscription {
    bus.subscribe_to_signal(
        Some("org.freedesktop.DBus"),
        Some("org.freedesktop.DBus"),
        Some("NameOwnerChanged"),
        Some("/org/freedesktop/DBus"),
        Some(name),
        gio::DBusSignalFlags::NONE,
        move |signal| changed(!signal.parameters.child_get::<String>(2).is_empty()),
    )
}

fn installed(app: &str) -> Option<gio::AppInfo> {
    gio::AppInfo::all()
        .into_iter()
        .find(|info| info.id().is_some_and(|id| id == app))
}

fn open(uri: &str) {
    gio::AppInfo::launch_default_for_uri_async(
        uri,
        gio::AppLaunchContext::NONE,
        gio::Cancellable::NONE,
        |_| {},
    );
}
