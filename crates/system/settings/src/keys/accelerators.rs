use gvdb::read::File;

use crate::Snapshot;
use crate::stored::defaults::{schema_folders, value};

/// Everything these schemas bind keys to, as chosen or by default.
pub fn bound(schemas: &[&str]) -> Vec<String> {
    let chosen = Snapshot::current();
    let compiled: Vec<File> = schema_folders()
        .iter()
        .filter_map(|folder| File::from_file(&folder.join("gschemas.compiled")).ok())
        .collect();
    let tables: Vec<_> = compiled
        .iter()
        .filter_map(|file| file.hash_table().ok())
        .collect();
    let mut found = Vec::new();
    for schema in schemas {
        let Some(keys) = tables
            .iter()
            .find_map(|table| table.get_hash_table(schema).ok())
        else {
            continue;
        };
        let path = keys.get::<String>(".path").unwrap_or_default();
        for key in keys.keys().flatten().filter(|key| !key.starts_with('.')) {
            let full = format!("{path}{key}");
            match chosen.list(&full).or_else(|| value(&keys, &key)) {
                Some(list) => found.extend::<Vec<String>>(list),
                None => found
                    .extend::<Option<String>>(chosen.text(&full).or_else(|| value(&keys, &key))),
            }
        }
    }
    found
}
