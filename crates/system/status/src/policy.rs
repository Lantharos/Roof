use std::env;
use std::fs;

use serde_json::Value;

const PUBLISHED: &str = "/run/luft/policy/policy.json";
const DEVELOPMENT: &str = "KESTREL_POLICY";

pub struct Policy {
    published: Value,
}

impl Policy {
    pub fn read() -> Self {
        let path = env::var(DEVELOPMENT).unwrap_or_else(|_| PUBLISHED.into());
        let published = fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(Value::Null);
        Self { published }
    }

    fn allows(&self, what: &str) -> bool {
        self.published["screen-capture"][what]
            .as_bool()
            .unwrap_or(true)
    }

    pub fn screenshots(&self) -> bool {
        self.allows("screenshots")
    }

    pub fn recording(&self) -> bool {
        self.allows("recording")
    }
}
