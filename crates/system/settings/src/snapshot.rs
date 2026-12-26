use std::collections::HashMap;

use crate::INPUT_SOURCES;
use crate::databases::Databases;

#[derive(Default)]
pub struct Snapshot {
    databases: Databases,
}

macro_rules! read {
    ($snapshot:expr, $key:expr, $kind:ty) => {
        $snapshot
            .databases
            .iter()
            .find_map(|file| file.hash_table().ok()?.get::<$kind>($key).ok())
    };
}

impl Snapshot {
    pub fn current() -> Self {
        Self {
            databases: Databases::open(),
        }
    }

    pub fn flag(&self, key: &str, fallback: bool) -> bool {
        read!(self, key, bool).unwrap_or(fallback)
    }

    pub fn number(&self, key: &str, fallback: f64) -> f64 {
        read!(self, key, f64).unwrap_or(fallback)
    }

    pub fn integer(&self, key: &str, fallback: i32) -> i32 {
        read!(self, key, i32).unwrap_or(fallback)
    }

    pub fn unsigned(&self, key: &str, fallback: u32) -> u32 {
        read!(self, key, u32).unwrap_or(fallback)
    }

    pub fn text(&self, key: &str) -> Option<String> {
        read!(self, key, String).or_else(|| crate::defaults::text(key))
    }

    pub fn list(&self, key: &str) -> Option<Vec<String>> {
        read!(self, key, Vec<String>)
    }

    pub fn time(&self, key: &str) -> Option<i64> {
        read!(self, key, i64)
    }

    pub fn point(&self, key: &str) -> Option<(f64, f64)> {
        read!(self, key, (f64, f64))
    }

    pub fn points(&self, key: &str) -> HashMap<String, (f64, f64)> {
        read!(self, key, HashMap<String, (f64, f64)>).unwrap_or_default()
    }

    pub fn couples(&self, key: &str) -> Vec<(String, String)> {
        read!(self, key, Vec<(String, String)>).unwrap_or_default()
    }

    pub fn has_input_methods(&self) -> bool {
        self.couples(INPUT_SOURCES)
            .iter()
            .any(|(kind, _)| kind == "ibus")
    }

    pub fn pairs(&self, key: &str) -> Vec<(String, String)> {
        read!(self, key, HashMap<String, String>)
            .map(|pairs| pairs.into_iter().collect())
            .unwrap_or_default()
    }

    pub(crate) fn groups(&self, key: &str) -> Option<Vec<(String, Vec<String>)>> {
        read!(self, key, Vec<(String, Vec<String>)>)
    }
}
