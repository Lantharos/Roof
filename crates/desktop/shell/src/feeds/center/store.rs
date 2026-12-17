use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

pub(super) struct Reply {
    pub(super) label: String,
    pub(super) placeholder: String,
}

pub(super) struct Entry {
    pub(super) sender: String,
    pub(super) app: String,
    pub(super) name: String,
    pub(super) icon: Option<PathBuf>,
    pub(super) title: String,
    pub(super) body: String,
    pub(super) image: Option<PathBuf>,
    pub(super) urgency: u8,
    pub(super) sound: Option<String>,
    pub(super) fallback_sound: bool,
    pub(super) policy: settings::NotificationPolicy,
    pub(super) pid: Option<u32>,
    pub(super) resident: bool,
    pub(super) transient: bool,
    pub(super) actions: Vec<(String, String)>,
    pub(super) activatable: bool,
    pub(super) reply: Option<Reply>,
}

struct Stored {
    entry: Entry,
    time: u64,
    revision: u32,
    seen: bool,
}

#[derive(Default)]
pub(super) struct Store {
    entries: BTreeMap<u32, Stored>,
    next: u32,
}

impl Store {
    pub(super) fn put(&mut self, replaces: u32, entry: Entry) -> u32 {
        let time = now();
        if let Some(stored) = self.entries.get_mut(&replaces)
            && stored.entry.sender == entry.sender
        {
            stored.entry = entry;
            stored.time = time;
            stored.revision += 1;
            stored.seen = false;
            return replaces;
        }
        self.next += 1;
        let stored = Stored {
            entry,
            time,
            revision: 0,
            seen: false,
        };
        self.entries.insert(self.next, stored);
        self.next
    }

    pub(super) fn get(&self, id: u32) -> Option<&Entry> {
        self.entries.get(&id).map(|stored| &stored.entry)
    }

    pub(super) fn remove(&mut self, id: u32) -> Option<Entry> {
        self.entries.remove(&id).map(|stored| stored.entry)
    }

    pub(super) fn see(&mut self, ids: &[u32]) -> bool {
        let mut changed = false;
        for id in ids {
            if let Some(stored) = self.entries.get_mut(id)
                && !stored.seen
            {
                stored.seen = true;
                changed = true;
            }
        }
        changed
    }

    pub(super) fn refresh_policies(&mut self) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        let settings = settings::Snapshot::current();
        let mut changed = false;
        for stored in self.entries.values_mut() {
            let entry = &mut stored.entry;
            let policy = settings.notification_policy(&entry.app);
            if entry.policy != policy {
                entry.policy = policy;
                changed = true;
            }
        }
        changed
    }

    pub(super) fn unseen_json(&self) -> String {
        let mut unseen: Vec<(&u32, &Stored)> = self
            .entries
            .iter()
            .filter(|(_, stored)| {
                !stored.seen && stored.entry.policy.enabled && stored.entry.policy.keep
            })
            .collect();
        unseen.sort_by_key(|(_, stored)| std::cmp::Reverse(stored.time));
        let entries: Vec<Value> = unseen
            .into_iter()
            .map(|(id, stored)| {
                json!({
                    "id": id,
                    "app": stored.entry.app,
                    "name": stored.entry.name,
                    "icon": stored.entry.icon,
                    "title": stored.entry.title,
                    "body": stored.entry.body,
                    "urgency": stored.entry.urgency,
                })
            })
            .collect();
        Value::Array(entries).to_string()
    }

    pub(super) fn json(&self) -> String {
        let entries: Vec<Value> = self
            .entries
            .iter()
            .map(|(id, stored)| describe(*id, stored))
            .collect();
        Value::Array(entries).to_string()
    }
}

fn describe(id: u32, stored: &Stored) -> Value {
    let entry = &stored.entry;
    let actions: Vec<Value> = entry
        .actions
        .iter()
        .map(|(key, label)| json!({ "key": key, "label": label }))
        .collect();
    let reply = entry.reply.as_ref().map_or(
        Value::Null,
        |reply| json!({ "label": reply.label, "placeholder": reply.placeholder }),
    );
    let sound_sender = entry.fallback_sound.then(|| {
        let short = entry.app.rsplit('.').next().unwrap_or(&entry.app);
        json!({ "pid": entry.pid, "names": [entry.app, short, entry.name] })
    });
    json!({
        "id": id,
        "app": entry.app,
        "name": entry.name,
        "icon": entry.icon,
        "title": entry.title,
        "body": entry.body,
        "image": entry.image,
        "urgency": entry.urgency,
        "sound": entry.sound,
        "soundSender": sound_sender,
        "enabled": entry.policy.enabled,
        "banners": entry.policy.banners,
        "expanded": entry.policy.expanded,
        "duringQuiet": entry.policy.during_quiet,
        "keep": entry.policy.keep,
        "resident": entry.resident,
        "transient": entry.transient,
        "actions": actions,
        "activatable": entry.activatable,
        "reply": reply,
        "time": stored.time,
        "revision": stored.revision,
    })
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}
