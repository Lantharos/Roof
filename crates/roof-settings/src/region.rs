use gvdb::read::File;

use crate::Watcher;

const REGION: &str = "/system/locale/region";

impl Watcher {
    pub fn region(&self) -> String {
        File::from_file(&self.database)
            .ok()
            .and_then(|file| file.hash_table().ok()?.get::<String>(REGION).ok())
            .unwrap_or_default()
    }
}
