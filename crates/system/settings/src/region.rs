use crate::Watcher;

const REGION: &str = "/system/locale/region";

impl Watcher {
    pub fn region(&self) -> String {
        self.snapshot().text(REGION).unwrap_or_default()
    }
}
