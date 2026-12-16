use std::collections::HashMap;

use serde_json::{Map, Value, json};
use zbus::{OwnedVariant, Variant};

pub(super) const ALLOWED: u32 = 0;
pub(super) const DENIED: u32 = 1;
pub(super) const DISMISSED: u32 = 2;
pub(super) const ALTERNATIVE: u32 = 3;

pub(super) type Options = HashMap<String, OwnedVariant>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Access,
    Password,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Access => "access",
            Kind::Password => "password",
        }
    }
}

/// What a prompt shows: its kind and the texts and switches the caller
/// gave, which the dialog fills in with its own words where they're missing.
pub(super) fn prompt(kind: Kind, options: &Options, icon: Option<&str>) -> Value {
    let mut request: Map<String, Value> = options
        .iter()
        .filter_map(|(key, value)| {
            let value = match &**value {
                Variant::Str(text) => json!(text.as_str()),
                Variant::Bool(flag) => json!(flag),
                _ => return None,
            };
            Some((key.clone(), value))
        })
        .collect();
    if let Some(icon) = icon {
        request.entry("icon").or_insert_with(|| json!(icon));
    }
    json!({ "kind": kind.name(), "request": request })
}
