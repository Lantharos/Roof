use super::{Actions, Copier, Desktop, Variant, glib, open};
use crate::L10N;
use gio::prelude::*;
use i18n::t;
use std::cell::RefCell;
use std::rc::Rc;
const POST: &str = "com.lantharos.Kestrel.Post";
const PATH: &str = "/com/lantharos/Kestrel/Post";
const SCHEMA: &str = "com.lantharos.kestrel.post";

pub(super) fn watch(
    desk: &Desktop,
    copier: Copier,
) -> Option<(
    gio::Settings,
    gio::SignalSubscription,
    gio::SignalSubscription,
)> {
    let schema = gio::SettingsSchemaSource::default()?.lookup(SCHEMA, true)?;
    let settings = gio::Settings::new_full(&schema, gio::SettingsBackend::NONE, None);
    let target = desk.clone();
    let timer = Rc::new(RefCell::new(None::<glib::SourceId>));
    let sync = move |settings: &gio::Settings, key: &str| {
        let visibility = settings.string("visibility");
        if key == "visibility" {
            if let Some(previous) = timer.borrow_mut().take() {
                previous.remove()
            }
            if visibility == "everyone" {
                let settings = settings.clone();
                let running = timer.clone();
                let timeout = glib::timeout_add_seconds_local_once(600, move || {
                    running.borrow_mut().take();
                    let _ = settings.set_string("visibility", "your-devices");
                });
                *timer.borrow_mut() = Some(timeout);
            }
        }
        let devices = settings
            .value("devices")
            .get::<Vec<(String, String)>>()
            .unwrap_or_default();
        let trusted: Vec<_> = devices.into_iter().map(|(id, _)| id).collect();
        let config = (
            visibility.as_str(),
            settings.string("name").as_str(),
            settings.string("folder").as_str(),
            trusted,
        )
            .to_variant();
        call(&target, "Configure", config);
    };
    sync(&settings, "visibility");
    let sync = Rc::new(sync);
    let update = sync.clone();
    settings.connect_changed(None, move |settings, key| update(settings, key));
    let prefs = settings.clone();
    let owner = desk.bus.subscribe_to_signal(
        Some("org.freedesktop.DBus"),
        Some("org.freedesktop.DBus"),
        Some("NameOwnerChanged"),
        Some("/org/freedesktop/DBus"),
        Some(POST),
        gio::DBusSignalFlags::NONE,
        move |signal| {
            if !signal.parameters.child_get::<String>(2).is_empty() {
                sync(&prefs, "owner");
            }
        },
    );
    let state = Rc::new(Inbox {
        desk: desk.clone(),
        prefs: settings.clone(),
        copier,
        transfers: Default::default(),
    });
    let signals = desk.bus.subscribe_to_signal(
        Some(POST),
        Some(POST),
        None,
        Some(PATH),
        None,
        gio::DBusSignalFlags::NONE,
        move |signal| {
            state.event(signal.signal_name, signal.parameters);
        },
    );
    Some((settings, signals, owner))
}
fn call(desk: &Desktop, method: &str, args: Variant) {
    desk.bus.call(
        Some(POST),
        PATH,
        POST,
        method,
        Some(&args),
        None,
        gio::DBusCallFlags::NONE,
        -1,
        gio::Cancellable::NONE,
        |_| {},
    );
}

type Peer = (String, String, String, String, bool);
type Files = Vec<(String, u64, String)>;
struct Inbox {
    desk: Desktop,
    prefs: gio::Settings,
    copier: Copier,
    transfers: RefCell<std::collections::HashMap<String, (u32, String)>>,
}

fn trust(settings: &gio::Settings, peer: &Peer) {
    let mut peers = settings
        .value("devices")
        .get::<Vec<(String, String)>>()
        .unwrap_or_default();
    peers.retain(|(id, _)| *id != peer.0);
    peers.push((peer.0.clone(), peer.1.clone()));
    let _ = settings.set_value("devices", &peers.to_variant());
}

impl Inbox {
    fn event(self: &Rc<Self>, signal: &str, args: &Variant) {
        match signal {
            "Paired" => trust(&self.prefs, &args.child_get(0)),
            "Text" => {
                let Some((peer, text, trusted)) = args.get::<(Peer, String, bool)>() else {
                    return;
                };
                let device = peer.1.as_str();
                let mut choices = Actions::new();
                let copied = trusted && self.prefs.boolean("copy-text");
                let title = if copied {
                    self.copier.text(text.clone());
                    t!(L10N, "post-text-copied", device = device)
                } else {
                    let copy = self.copier.clone();
                    let value = text.clone();
                    choices.push((t!(L10N, "post-copy"), Box::new(move || copy.text(value))));
                    t!(L10N, "post-sent-text", device = device)
                };
                if text.starts_with("https://") || text.starts_with("http://") {
                    let url = text.clone();
                    choices.push((t!(L10N, "post-open-link"), Box::new(move || open(&url))));
                }
                let desk = self.desk.clone();
                glib::spawn_future_local(async move {
                    desk.notify(
                        0,
                        "send-to",
                        title,
                        if copied { String::new() } else { text },
                        choices,
                    )
                    .await;
                });
            }
            "Offer" => {
                let Some((id, peer, files, size)) = args.get::<(String, Peer, Files, u64)>() else {
                    return;
                };
                let names = files
                    .iter()
                    .take(3)
                    .map(|file| file.0.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let title = t!(L10N, "post-incoming", device = peer.1.as_str());
                let mut buttons = Actions::new();
                for (method, label) in [
                    ("Decline", t!(L10N, "post-decline")),
                    ("Accept", t!(L10N, "post-accept")),
                ] {
                    let desk = self.desk.clone();
                    let request = (&id,).to_variant();
                    buttons.push((label, Box::new(move || call(&desk, method, request))));
                }
                if peer.4 {
                    let desk = self.desk.clone();
                    let prefs = self.prefs.clone();
                    let request = (&id,).to_variant();
                    buttons.push((
                        t!(L10N, "post-trust"),
                        Box::new(move || {
                            trust(&prefs, &peer);
                            call(&desk, "Accept", request);
                        }),
                    ));
                }
                self.show(
                    id,
                    title,
                    format!("{names} · {}", glib::format_size(size)),
                    buttons,
                );
            }
            "Transfer" => {
                let Some((id, _, device, stage, (done, total, _))) =
                    args.get::<(String, String, String, String, (u64, u64, u32))>()
                else {
                    return;
                };
                if stage == "pin" || stage == "wrong-pin" {
                    let desk = self.desk.clone();
                    glib::spawn_future_local(async move {
                        let params = (&id, device, stage == "wrong-pin").to_variant();
                        let result = desk
                            .bus
                            .call_future(
                                Some("com.lantharos.Roof"),
                                "/com/lantharos/Roof/Dialogs",
                                "com.lantharos.Roof.Dialogs",
                                "PostPin",
                                Some(&params),
                                None,
                                gio::DBusCallFlags::NONE,
                                i32::MAX,
                            )
                            .await;
                        if let Ok(reply) = result
                            && let Some((pin,)) = reply.get::<(String,)>()
                            && !pin.is_empty()
                        {
                            call(&desk, "AnswerPin", (id, pin).to_variant());
                        } else {
                            call(&desk, "Cancel", (id,).to_variant());
                        }
                    });
                    return;
                }
                let detail = if let Some(percent) = done.saturating_mul(100).checked_div(total) {
                    format!("{percent}%")
                } else {
                    glib::format_size(done).to_string()
                };
                let desk = self.desk.clone();
                let args = (&id,).to_variant();
                self.show(
                    id,
                    device,
                    detail,
                    vec![(
                        t!(L10N, "post-cancel"),
                        Box::new(move || call(&desk, "Cancel", args)),
                    )],
                );
            }
            "Finished" => {
                let Some((id, direction, device, outcome, paths)) =
                    args.get::<(String, String, String, String, Vec<String>)>()
                else {
                    return;
                };
                if let Some((old, _)) = self.transfers.borrow_mut().remove(&id) {
                    self.desk.close(old)
                }
                if outcome == "cancelled" {
                    return;
                }
                let mut buttons = Actions::new();
                let title = if outcome != "done" {
                    t!(L10N, "post-interrupted", device = device.as_str())
                } else if direction == "in" {
                    t!(L10N, "post-arrived", device = device.as_str())
                } else {
                    t!(L10N, "post-complete", device = device.as_str())
                };
                if let Some(first) = paths.first() {
                    let file = gio::File::for_path(first);
                    if paths.len() == 1 && self.prefs.boolean("copy-picture") {
                        self.copy_picture(&file);
                    }
                    let bus = self.desk.bus.clone();
                    let uris = paths
                        .iter()
                        .map(|p| gio::File::for_path(p).uri().to_string())
                        .collect::<Vec<_>>();
                    buttons.push((
                        t!(L10N, "post-show-folder"),
                        Box::new(move || {
                            bus.call(
                                Some("org.freedesktop.FileManager1"),
                                "/org/freedesktop/FileManager1",
                                "org.freedesktop.FileManager1",
                                "ShowItems",
                                Some(&(&uris, "").to_variant()),
                                None,
                                gio::DBusCallFlags::NONE,
                                -1,
                                gio::Cancellable::NONE,
                                |_| {},
                            );
                        }),
                    ));
                    let target = if paths.len() == 1 {
                        file
                    } else {
                        file.parent().unwrap_or(file)
                    };
                    buttons.push((t!(L10N, "post-open"), Box::new(move || open(&target.uri()))));
                }
                let desk = self.desk.clone();
                glib::spawn_future_local(async move {
                    desk.notify(0, "send-to", title, String::new(), buttons)
                        .await;
                });
            }
            _ => {}
        }
    }

    fn copy_picture(&self, file: &gio::File) {
        let Some(path) = file.path() else { return };
        let mime = match path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "webp" => "image/webp",
            _ => return,
        };
        let copy = self.copier.clone();
        file.load_contents_async(gio::Cancellable::NONE, move |result| {
            if let Ok((bytes, _)) = result {
                copy.picture(mime, bytes.to_vec())
            }
        });
    }

    fn show(self: &Rc<Self>, id: String, title: String, detail: String, buttons: Actions) {
        let mut transfers = self.transfers.borrow_mut();
        let state = transfers.entry(id.clone()).or_default();
        if state.1 == detail {
            return;
        }
        state.1 = detail.clone();
        let old = state.0;
        let inner = self.clone();
        glib::spawn_future_local(async move {
            let notice = inner
                .desk
                .notify(old, "send-to", title, detail.clone(), buttons)
                .await;
            if let Some(state) = inner.transfers.borrow_mut().get_mut(&id)
                && state.1 == detail
            {
                state.0 = notice;
            } else if old == 0 {
                inner.desk.close(notice);
            }
        });
    }
}
