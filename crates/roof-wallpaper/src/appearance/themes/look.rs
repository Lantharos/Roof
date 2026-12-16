use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use serde_json::Value;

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

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn written(signature: &str, value: &Value) -> Option<String> {
    match (signature, value) {
        ("b", Value::Bool(flag)) => Some(flag.to_string()),
        ("s", Value::String(text)) => Some(quoted(text)),
        ("d", Value::Number(number)) => Some(format!("{:?}", number.as_f64()?)),
        ("i" | "x", Value::Number(number)) => Some(number.as_i64()?.to_string()),
        ("u" | "t", Value::Number(number)) => Some(number.as_u64()?.to_string()),
        ("as", Value::Array(items)) => {
            let items: Option<Vec<String>> = items.iter().map(|item| written("s", item)).collect();
            Some(format!("[{}]", items?.join(", ")))
        }
        (tuple, Value::Array(items)) if tuple.starts_with('(') && tuple.ends_with(')') => {
            let members: Vec<String> = tuple[1..tuple.len() - 1]
                .chars()
                .map(String::from)
                .collect();
            (members.len() == items.len()).then_some(())?;
            let items: Option<Vec<String>> = members
                .iter()
                .zip(items)
                .map(|(member, item)| written(member, item))
                .collect();
            Some(format!("({})", items?.join(", ")))
        }
        _ => None,
    }
}

fn checked(schema: &str, key: &str, value: &Value) -> Option<String> {
    match range_of(schema, key)? {
        Range::Typed(signature) => written(&signature, value),
        Range::Choice(choices) => value
            .as_str()
            .filter(|choice| choices.iter().any(|known| known == choice))
            .map(quoted),
        Range::Between(signature, low, high) => value
            .as_f64()
            .filter(|number| (low..=high).contains(number))
            .and_then(|_| written(&signature, value)),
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

pub(super) fn apply(settings: &Values) {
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
    for (schema, keys) in LOOK {
        for key in keys
            .iter()
            .filter(|key| schema != BACKGROUND || !stills.contains(key))
        {
            let chosen = settings.get(schema).and_then(|values| values.get(*key));
            let set = match chosen.and_then(|value| checked(schema, key, value)) {
                Some(text) => gsettings(&["set", schema, key, &text]),
                None => gsettings(&["reset", schema, key]),
            };
            if set.is_none() {
                eprintln!("roof-wallpaper: {schema} {key} wasn't changed");
            }
        }
    }
}
