use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};

use gvdb::read::File;
use serde_json::{Map, Number, Value};
use zgvariant::serialized::Context;
use zgvariant::{Endian, Variant, to_bytes};
use zvariant::Value as Stored;

pub struct Dconf {
    pub database: PathBuf,
}

impl Dconf {
    pub fn new() -> Self {
        let config = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")))
            .unwrap_or_default();
        Self {
            database: config.join("dconf/user"),
        }
    }

    pub fn read(&self, keys: &[String]) -> Value {
        let file = File::from_file(&self.database).ok();
        let table = file.as_ref().and_then(|file| file.hash_table().ok());
        let values = keys.iter().map(|key| {
            let value = table
                .as_ref()
                .and_then(|table| table.get_value(key).ok())
                .map_or(Value::Null, |value| json(&value));
            (key.clone(), value)
        });
        Value::Object(values.collect())
    }
}

fn json(value: &Stored) -> Value {
    match value {
        Stored::U8(value) => Value::from(*value),
        Stored::Bool(value) => Value::from(*value),
        Stored::I16(value) => Value::from(*value),
        Stored::U16(value) => Value::from(*value),
        Stored::I32(value) => Value::from(*value),
        Stored::U32(value) => Value::from(*value),
        Stored::I64(value) => Value::from(*value),
        Stored::U64(value) => Value::from(*value),
        Stored::F64(value) => Number::from_f64(*value).map_or(Value::Null, Value::Number),
        Stored::Str(value) => Value::from(value.as_str()),
        Stored::ObjectPath(value) => Value::from(value.as_str()),
        Stored::Value(inner) => json(inner),
        Stored::Array(array) => Value::Array(array.inner().iter().map(json).collect()),
        Stored::Dict(dict) => Value::Object(
            dict.iter()
                .map(|(key, value)| {
                    let key = match json(key) {
                        Value::String(text) => text,
                        other => other.to_string(),
                    };
                    (key, json(value))
                })
                .collect::<Map<_, _>>(),
        ),
        Stored::Structure(structure) => Value::Array(structure.fields().iter().map(json).collect()),
        _ => Value::Null,
    }
}

pub fn change(key: &str, value: &Value) -> Result<Vec<u8>, String> {
    let name = key.rsplit('/').next().unwrap_or_default();
    let wrong = || format!("{value} doesn't fit {key}");
    let encoded: Variant = match name {
        "placed" | "app-lines" => Variant::from(value.as_str().ok_or_else(wrong)?),
        "screen-effects-off" => Variant::Bool(value.as_bool().ok_or_else(wrong)?),
        "disabled-extensions" => Variant::from(strings(value).ok_or_else(wrong)?),
        "extension-settings" => {
            let mut all: HashMap<String, HashMap<String, Variant>> = HashMap::new();
            for (id, own) in value.as_object().ok_or_else(wrong)? {
                let mut values = HashMap::new();
                for (setting, chosen) in own.as_object().ok_or_else(wrong)? {
                    values.insert(setting.clone(), setting_value(chosen).ok_or_else(wrong)?);
                }
                all.insert(id.clone(), values);
            }
            Variant::from(all)
        }
        "extension-problems" => {
            let mut problems: HashMap<String, (String, String)> = HashMap::new();
            for (id, problem) in value.as_object().ok_or_else(wrong)? {
                let pair = strings(problem)
                    .filter(|pair| pair.len() == 2)
                    .ok_or_else(wrong)?;
                problems.insert(id.clone(), (pair[0].clone(), pair[1].clone()));
            }
            Variant::from(problems)
        }
        "extension-shortcuts" => {
            let mut chosen: HashMap<String, HashMap<String, Vec<String>>> = HashMap::new();
            for (id, own) in value.as_object().ok_or_else(wrong)? {
                let mut keys = HashMap::new();
                for (shortcut, accelerators) in own.as_object().ok_or_else(wrong)? {
                    keys.insert(shortcut.clone(), strings(accelerators).ok_or_else(wrong)?);
                }
                chosen.insert(id.clone(), keys);
            }
            Variant::from(chosen)
        }
        _ => return Err(format!("{key} isn't one the extensions keep")),
    };
    let change = HashMap::from([(key, Some(encoded))]);
    to_bytes(Context::new(Endian::Little, 0), &change)
        .map(|bytes| bytes.bytes().to_vec())
        .map_err(|error| error.to_string())
}

fn strings(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_owned))
        .collect()
}

fn setting_value(value: &Value) -> Option<Variant<'static>> {
    Some(match value {
        Value::Bool(value) => Variant::Bool(*value),
        Value::Number(number) => Variant::F64(number.as_f64()?),
        Value::String(text) => Variant::from(text.clone()),
        Value::Array(_) => Variant::from(strings(value)?),
        _ => return None,
    })
}

pub fn look(values: HashMap<String, Value>) -> Result<Vec<u8>, String> {
    let mut changes = HashMap::new();
    for (key, value) in values {
        let variant = if value.is_null() {
            None
        } else {
            let invalid = || format!("{key} has an invalid setting");
            Some(match key.as_str() {
                "/com/lantharos/kestrel/taskbar-size" => Variant::I32(
                    value
                        .as_i64()
                        .and_then(|n| n.try_into().ok())
                        .ok_or_else(invalid)?,
                ),
                "/com/lantharos/kestrel/wallpaper-shuffle-every" => Variant::U32(
                    value
                        .as_u64()
                        .and_then(|n| n.try_into().ok())
                        .ok_or_else(invalid)?,
                ),
                "/com/lantharos/kestrel/wallpaper-focus"
                | "/com/lantharos/kestrel/wallpaper-focus-dark" => {
                    let pair: (f64, f64) = serde_json::from_value(value).map_err(|_| invalid())?;
                    Variant::from(pair)
                }
                "/com/lantharos/kestrel/taskbar-arrangement" => {
                    let islands: Vec<(String, Vec<String>)> =
                        serde_json::from_value(value).map_err(|_| invalid())?;
                    Variant::from(islands)
                }
                _ => setting_value(&value).ok_or_else(invalid)?,
            })
        };
        changes.insert(key, variant);
    }
    to_bytes(Context::new(Endian::Little, 0), &changes)
        .map(|bytes| bytes.bytes().to_vec())
        .map_err(|error| error.to_string())
}
