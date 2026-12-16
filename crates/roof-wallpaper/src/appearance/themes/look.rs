use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use roof_settings::Changes;
use serde_json::Value;
use zgvariant::{Array, Signature, StructureBuilder, Variant};

pub(super) const INTERFACE: &str = "org.gnome.desktop.interface";
pub(super) const BACKGROUND: &str = "org.gnome.desktop.background";
pub(super) const KESTREL: &str = "com.lantharos.kestrel";
const GLASS: &str = "com.lantharos.kestrel.glass";
const DESKTOP: &str = "com.lantharos.kestrel.desktop";

pub(super) type Values = BTreeMap<String, BTreeMap<String, Value>>;

const LOOK: [(&str, &[&str]); 5] = [
    (
        INTERFACE,
        &[
            "color-scheme",
            "font-name",
            "document-font-name",
            "monospace-font-name",
            "cursor-theme",
        ],
    ),
    (
        BACKGROUND,
        &["picture-uri", "picture-uri-dark", "picture-options"],
    ),
    (
        KESTREL,
        &[
            "live-wallpaper",
            "live-wallpaper-dark",
            "wallpaper-focus",
            "wallpaper-focus-dark",
            "wallpaper-shuffle",
            "wallpaper-shuffle-every",
            "dark-schedule",
            "dark-schedule-from",
            "dark-schedule-to",
            "accent",
            "accent-color",
            "pure-black",
            "rounded-window-corners",
            "taskbar-arrangement",
            "taskbar-style",
            "taskbar-look",
            "taskbar-size",
            "gust-look",
            "app-icon-style",
            "app-icon-tint",
            "theme-apps",
            "lock-screen-material",
            "lock-screen-clock",
            "lock-screen-clock-place",
            "lock-screen-clock-color",
            "lock-screen-clock-size",
            "lock-screen-date",
            "lock-screen-widgets-place",
            "lock-screen-sign-in-place",
            "lock-screen-transition",
        ],
    ),
    (
        GLASS,
        &[
            "taskbar",
            "surfaces",
            "windows",
            "see-through",
            "widgets",
            "blurs",
            "rina-frost",
        ],
    ),
    (DESKTOP, &["icons", "arrangement", "sort", "size"]),
];
const STILLS: [(&str, &str); 2] = [
    ("live-wallpaper", "picture-uri"),
    ("live-wallpaper-dark", "picture-uri-dark"),
];

#[derive(Debug)]
pub(crate) struct Unreadable;

impl std::fmt::Display for Unreadable {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the theme can't be read")
    }
}

impl std::error::Error for Unreadable {}

enum Range {
    Typed(String),
    Choice(Vec<String>),
    Between(String, f64, f64),
}

fn gsettings(arguments: &[&str]) -> Option<String> {
    let output = Command::new("gsettings")
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn range_of(schema: &str, key: &str) -> Option<Range> {
    let described = gsettings(&["range", schema, key])?;
    let mut lines = described.lines();
    let (kind, rest) = lines.next()?.split_once(' ').unwrap_or(("enum", ""));
    Some(match kind {
        "type" => Range::Typed(rest.to_owned()),
        "range" => {
            let mut parts = rest.split(' ');
            let signature = parts.next()?.to_owned();
            let low = parts.next()?.parse().ok()?;
            let high = parts.next()?.parse().ok()?;
            Range::Between(signature, low, high)
        }
        _ => Range::Choice(
            lines
                .map(|choice| choice.trim_matches('\'').to_owned())
                .collect(),
        ),
    })
}

fn variant(signature: &Signature, value: &Value) -> Option<Variant<'static>> {
    Some(match (signature, value) {
        (Signature::Bool, Value::Bool(flag)) => Variant::from(*flag),
        (Signature::Str, Value::String(text)) => Variant::from(text.clone()),
        (Signature::F64, Value::Number(number)) => Variant::from(number.as_f64()?),
        (Signature::I32, Value::Number(number)) => {
            Variant::from(i32::try_from(number.as_i64()?).ok()?)
        }
        (Signature::U32, Value::Number(number)) => {
            Variant::from(u32::try_from(number.as_u64()?).ok()?)
        }
        (Signature::I64, Value::Number(number)) => Variant::from(number.as_i64()?),
        (Signature::U64, Value::Number(number)) => Variant::from(number.as_u64()?),
        (Signature::Array(element), Value::Array(items)) => {
            let mut array = Array::new(element);
            for item in items {
                array.append(variant(element, item)?).ok()?;
            }
            Variant::Array(array)
        }
        (Signature::Structure(fields), Value::Array(items)) => {
            (fields.iter().count() == items.len()).then_some(())?;
            let mut structure = StructureBuilder::new();
            for (field, item) in fields.iter().zip(items) {
                structure.push_value(variant(field, item)?);
            }
            Variant::Structure(structure.build().ok()?)
        }
        _ => return None,
    })
}

fn typed(signature: &str, value: &Value) -> Option<Variant<'static>> {
    variant(&signature.parse().ok()?, value)
}

fn checked(schema: &str, key: &str, value: &Value) -> Option<Variant<'static>> {
    match range_of(schema, key)? {
        Range::Typed(signature) => typed(&signature, value),
        Range::Choice(choices) => value
            .as_str()
            .filter(|choice| choices.iter().any(|known| known == choice))
            .map(|choice| Variant::from(choice.to_owned())),
        Range::Between(signature, low, high) => value
            .as_f64()
            .filter(|number| (low..=high).contains(number))
            .and_then(|_| typed(&signature, value)),
    }
}

pub(super) fn validate(settings: &Values) -> Result<(), Unreadable> {
    for (schema, keys) in LOOK {
        let Some(values) = settings.get(schema) else {
            continue;
        };
        for (key, value) in values
            .iter()
            .filter(|(key, _)| keys.contains(&key.as_str()))
        {
            if range_of(schema, key).is_some() && checked(schema, key, value).is_none() {
                return Err(Unreadable);
            }
        }
    }
    Ok(())
}

pub(super) fn changes(settings: &Values) -> Changes {
    let live = |key: &str| {
        settings
            .get(KESTREL)
            .and_then(|values| values.get(key))
            .and_then(Value::as_str)
            .is_some_and(|value| !value.is_empty())
    };
    let stills: Vec<&str> = STILLS
        .iter()
        .filter(|(moving, _)| live(moving))
        .map(|(_, still)| *still)
        .collect();
    let mut changes = Changes::new();
    for (schema, keys) in LOOK {
        let folder = format!("/{}/", schema.replace('.', "/"));
        for key in keys
            .iter()
            .filter(|key| schema != BACKGROUND || !stills.contains(key))
        {
            let chosen = settings.get(schema).and_then(|values| values.get(*key));
            changes.insert(
                format!("{folder}{key}"),
                chosen.and_then(|value| checked(schema, key, value)),
            );
        }
    }
    changes
}
