use std::collections::HashSet;
use std::thread;

use feeds::Notifier;
use gio::prelude::*;
use gio::{AppInfo, Cancellable, File, FileQueryInfoFlags};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Request {
    serial: u64,
    uris: Vec<String>,
    group: String,
}

pub(super) fn start(json: &str, notifier: Notifier) -> bool {
    let Ok(task) = serde_json::from_str::<Request>(json) else {
        return false;
    };
    thread::Builder::new()
        .name("roof-file-actions".into())
        .spawn(move || {
            let mut apps = Vec::new();
            let mut eject = false;
            let mut empty = false;
            let Some(first) = task.uris.first() else {
                return;
            };
            match task.group.as_str() {
                "files" => apps = handlers(&task.uris),
                "drives" => {
                    eject = File::for_uri(first)
                        .find_enclosing_mount(Cancellable::NONE)
                        .is_ok_and(|mount| {
                            mount.can_eject()
                                || mount.drive().is_some_and(|drive| drive.can_eject())
                        });
                }
                "special" if first == "trash:///" => {
                    empty = File::for_uri(first)
                        .query_info(
                            "trash::item-count",
                            FileQueryInfoFlags::NONE,
                            Cancellable::NONE,
                        )
                        .is_ok_and(|info| info.attribute_uint32("trash::item-count") == 0);
                }
                _ => (),
            }
            notifier.publish(
                "desktop-context",
                json!({"serial": task.serial, "apps": apps, "eject": eject, "empty": empty})
                    .to_string(),
            );
        })
        .is_ok()
}

fn handlers(uris: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut common: Option<Vec<String>> = None;
    for uri in uris {
        let Some(kind) = File::for_uri(uri)
            .query_info(
                "standard::content-type",
                FileQueryInfoFlags::NONE,
                Cancellable::NONE,
            )
            .ok()
            .and_then(|info| info.content_type())
        else {
            return Vec::new();
        };
        if !seen.insert(kind.clone()) {
            continue;
        }
        let apps = AppInfo::all_for_type(&kind)
            .into_iter()
            .filter(|app| app.should_show())
            .filter_map(|app| app.id().map(|id| id.to_string()))
            .collect::<Vec<_>>();
        if let Some(available) = &mut common {
            available.retain(|id| apps.contains(id));
        } else {
            common = Some(apps);
        }
    }
    common.unwrap_or_default()
}
