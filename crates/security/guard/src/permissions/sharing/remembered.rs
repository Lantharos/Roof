use std::env;
use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

const FILE: &str = "roof/sharing-grants.json";

#[derive(Clone)]
pub(crate) struct Grant {
    pub(crate) id: String,
    pub(crate) app: String,
    pub(crate) kind: String,
    pub(crate) revision: String,
    pub(crate) since: i64,
}

fn path() -> Option<PathBuf> {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .map(|data| data.join(FILE))
}

/// The choices apps may share the screen or take input by again without
/// asking, as the person remembered them.
pub(crate) fn load() -> Vec<Grant> {
    let Some(text) = path().and_then(|path| fs::read_to_string(path).ok()) else {
        return Vec::new();
    };
    let Ok(Value::Array(grants)) = serde_json::from_str(&text) else {
        eprintln!(
            "guard: which apps may share the screen without asking couldn't be read, so they'll ask again"
        );
        return Vec::new();
    };
    grants
        .iter()
        .filter_map(|grant| {
            Some(Grant {
                id: grant["id"].as_str()?.to_owned(),
                app: grant["app"].as_str()?.to_owned(),
                revision: grant["revision"].as_str().unwrap_or_default().to_owned(),
                kind: grant["kind"].as_str()?.to_owned(),
                since: grant["since"].as_i64()?,
            })
        })
        .collect()
}

pub(crate) fn save(grants: &[Grant]) {
    let Some(path) = path() else {
        return;
    };
    let grants: Vec<Value> = grants
        .iter()
        .map(|grant| json!({ "id": grant.id, "app": grant.app, "kind": grant.kind, "revision":grant.revision, "since": grant.since }))
        .collect();
    let partial = path.with_extension("json.partial");
    let saved = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&partial, Value::Array(grants).to_string()))
        .and_then(|()| fs::rename(&partial, &path));
    if let Err(error) = saved {
        eprintln!(
            "guard: which apps may share the screen without asking couldn't be kept: {error}"
        );
    }
}
