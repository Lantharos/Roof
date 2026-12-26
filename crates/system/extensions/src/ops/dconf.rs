use std::collections::HashMap;
use std::env;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use gvdb::read::File;
use serde_json::{Map, Number, Value};
use zgvariant::serialized::Context;
use zgvariant::{Endian, Variant, to_bytes};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    dev: u64,
    ino: u64,
    mtime: i64,
    mtime_nsec: i64,
    len: u64,
}

impl Stamp {
    fn of(path: &Path) -> Option<Self> {
        let meta = fs::metadata(path).ok()?;
        Some(Self {
            dev: meta.dev(),
            ino: meta.ino(),
            mtime: meta.mtime(),
            mtime_nsec: meta.mtime_nsec(),
            len: meta.len(),
        })
    }
}

pub struct Dconf {
    pub database: PathBuf,
    cached: Option<(Stamp, File<'static>)>,
}

impl Dconf {
    pub fn new() -> Self {
        let config = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")))
            .unwrap_or_default();
        Self {
            database: config.join("dconf/user"),
            cached: None,
        }
    }

    pub fn read(&mut self, keys: &[String]) -> Value {
        let stamp = Stamp::of(&self.database);
        match (stamp, self.cached.as_ref().map(|(s, _)| *s)) {
            (Some(now), Some(old)) if now == old => {}
            (Some(now), _) => {
                self.cached = File::from_file(&self.database).ok().map(|file| (now, file));
            }
            (None, _) => self.cached = None,
        }
        let table = self
            .cached
            .as_ref()
            .and_then(|(_, file)| file.hash_table().ok());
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

fn json(value: &Variant) -> Value {
    match value {
        Variant::U8(value) => Value::from(*value),
        Variant::Bool(value) => Value::from(*value),
        Variant::I16(value) => Value::from(*value),
        Variant::U16(value) => Value::from(*value),
        Variant::I32(value) => Value::from(*value),
        Variant::U32(value) => Value::from(*value),
        Variant::I64(value) => Value::from(*value),
        Variant::U64(value) => Value::from(*value),
        Variant::F64(value) => Number::from_f64(*value).map_or(Value::Null, Value::Number),
        Variant::Str(value) => Value::from(value.as_str()),
        Variant::ObjectPath(value) => Value::from(value.as_str()),
        Variant::Variant(inner) => json(inner),
        Variant::Array(array) => Value::Array(array.inner().iter().map(json).collect()),
        Variant::Dict(dict) => Value::Object(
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
        Variant::Structure(structure) => {
            Value::Array(structure.fields().iter().map(json).collect())
        }
        _ => Value::Null,
    }
}

pub fn change(key: &str, value: &Value) -> Result<Vec<u8>, String> {
    let name = key.rsplit('/').next().unwrap_or_default();
    let wrong = || format!("{value} doesn't fit {key}");
    let encoded: Variant = match name {
        "places" if key == "/com/lantharos/luft/desktop/places" => {
            Variant::from(value.as_str().ok_or_else(wrong)?)
        }
        "icons" if key == "/com/lantharos/luft/desktop/icons" => {
            Variant::Bool(value.as_bool().ok_or_else(wrong)?)
        }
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
