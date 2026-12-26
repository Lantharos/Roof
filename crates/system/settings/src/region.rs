use crate::Snapshot;

const REGION: &str = "/system/locale/region";

impl Snapshot {
    pub fn region(&self) -> String {
        self.text(REGION).unwrap_or_default()
    }
}
