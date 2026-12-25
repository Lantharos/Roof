use gvdb::read::File;

use crate::Snapshot;
use crate::defaults::{schema_folders, value};

/// Everything these schemas bind keys to, as chosen or by default.
pub fn bound(schemas: &[&str]) -> Vec<String> {
    let chosen = Snapshot::current();
    let folders = schema_folders();
    let mut found = Vec::new();
    for schema in schemas {
        for folder in &folders {
            let Ok(file) = File::from_file(&folder.join("gschemas.compiled")) else {
                continue;
            };
            let Ok(table) = file.hash_table() else {
                continue;
            };
            let Ok(keys) = table.get_hash_table(schema) else {
                continue;
            };
            let path = keys.get::<String>(".path").unwrap_or_default();
            for key in keys.keys().flatten().filter(|key| !key.starts_with('.')) {
                let full = format!("{path}{key}");
                match chosen.list(&full).or_else(|| value(&keys, &key)) {
                    Some(list) => found.extend::<Vec<String>>(list),
                    None => found.extend::<Option<String>>(
                        chosen.text(&full).or_else(|| value(&keys, &key)),
                    ),
                }
            }
            break;
        }
    }
    found
}
