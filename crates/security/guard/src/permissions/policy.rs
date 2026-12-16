use std::fs;

use serde_json::Value;

const PUBLISHED: &str = "/run/luft/policy/policy.json";

/// Whether the organization lets apps record the screen and windows.
pub(crate) fn recording_allowed() -> bool {
    fs::read_to_string(PUBLISHED)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|policy| policy["screen-capture"]["recording"].as_bool())
        .unwrap_or(true)
}
