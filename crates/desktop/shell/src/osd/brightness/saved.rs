use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

const DRM: &str = "/sys/class/drm";
const FILE: &str = "roof/brightness.json";
const NAME_DESCRIPTOR: u8 = 0xfc;
const SERIAL_DESCRIPTOR: u8 = 0xff;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Identity {
    vendor: String,
    product: String,
    serial: String,
    pub(super) color_mode: String,
    connector: String,
}

impl Identity {
    pub(super) fn of(connector: &str, color_mode: &str) -> Self {
        let edid = fs::read_dir(DRM)
            .into_iter()
            .flatten()
            .flatten()
            .find(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .strip_prefix("card")
                    .and_then(|rest| rest.split_once('-'))
                    .is_some_and(|(_, name)| name == connector)
            })
            .and_then(|entry| fs::read(entry.path().join("edid")).ok())
            .unwrap_or_default();
        let mut identity = parse(&edid);
        identity.connector = connector.to_owned();
        identity.color_mode = color_mode.to_owned();
        identity
    }

    pub(super) fn ddc_name(&self) -> String {
        format!("{}:{}:{}", self.vendor, self.product, self.serial)
    }

    fn same_monitor(&self, other: &Self) -> bool {
        self.vendor == other.vendor
            && self.product == other.product
            && self.serial == other.serial
            && self.color_mode == other.color_mode
    }
}

fn parse(edid: &[u8]) -> Identity {
    if edid.len() < 128 {
        return Identity::default();
    }
    let packed = u16::from_be_bytes([edid[8], edid[9]]);
    let vendor = [10, 5, 0]
        .map(|shift| char::from(b'@' + ((packed >> shift) & 0x1f) as u8))
        .iter()
        .collect();
    let descriptor = |kind: u8| {
        (0..4).find_map(|index| {
            let block = &edid[54 + index * 18..72 + index * 18];
            (block[..3] == [0, 0, 0] && block[3] == kind).then(|| {
                String::from_utf8_lossy(&block[5..])
                    .split('\n')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            })
        })
    };
    Identity {
        vendor,
        product: descriptor(NAME_DESCRIPTOR).unwrap_or_default(),
        serial: descriptor(SERIAL_DESCRIPTOR).unwrap_or_default(),
        color_mode: String::new(),
        connector: String::new(),
    }
}

fn path() -> Option<PathBuf> {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".local/state")))
        .map(|state| state.join(FILE))
}

fn load() -> Vec<(Identity, f64)> {
    let Some(text) = path().and_then(|path| fs::read_to_string(path).ok()) else {
        return Vec::new();
    };
    let Ok(Value::Array(entries)) = serde_json::from_str(&text) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            let text = |key: &str| entry[key].as_str().unwrap_or_default().to_owned();
            let identity = Identity {
                vendor: text("vendor"),
                product: text("product"),
                serial: text("serial"),
                color_mode: text("colorMode"),
                connector: text("connector"),
            };
            Some((identity, entry["brightness"].as_f64()?))
        })
        .collect()
}

pub(super) fn saved(identity: &Identity) -> Option<f64> {
    let saved = load();
    saved
        .iter()
        .find(|(known, _)| known == identity)
        .or_else(|| saved.iter().find(|(known, _)| known.same_monitor(identity)))
        .map(|(_, brightness)| *brightness)
}

pub(super) fn save(current: &[(Identity, f64)]) {
    let Some(path) = path() else {
        return;
    };
    let mut values = load();
    values.retain(|(known, _)| !current.iter().any(|(identity, _)| identity == known));
    values.extend(current.iter().cloned());
    let entries: Vec<Value> = values
        .iter()
        .map(|(identity, brightness)| {
            json!({
                "vendor": identity.vendor,
                "product": identity.product,
                "serial": identity.serial,
                "colorMode": identity.color_mode,
                "connector": identity.connector,
                "brightness": brightness,
            })
        })
        .collect();
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&path, Value::Array(entries).to_string()));
    if let Err(error) = written {
        eprintln!("shell: the brightness wasn't saved: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn edid_names_the_monitor() {
        let mut edid = vec![0u8; 128];
        edid[8..10].copy_from_slice(&[0x10, 0xac]);
        let name = [0, 0, 0, 0xfc, 0];
        edid[72..77].copy_from_slice(&name);
        edid[77..90].copy_from_slice(b"DELL U2720Q\n ");
        let serial = [0, 0, 0, 0xff, 0];
        edid[90..95].copy_from_slice(&serial);
        edid[95..108].copy_from_slice(b"7XQ5\n        ");
        let identity = parse(&edid);
        assert_eq!(identity.ddc_name(), "DEL:DELL U2720Q:7XQ5");
    }
}
