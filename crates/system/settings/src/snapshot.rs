use gvdb::read::File;

use crate::Watcher;

pub struct Snapshot {
    file: Option<File<'static>>,
}

macro_rules! read {
    ($snapshot:expr, $key:expr, $kind:ty) => {
        $snapshot
            .file
            .as_ref()
            .and_then(|file| file.hash_table().ok()?.get::<$kind>($key).ok())
    };
}

impl Snapshot {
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

    pub fn numbers(&self, key: &str) -> Option<(f64, f64)> {
        read!(self, key, (f64, f64))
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

    pub fn points(&self, key: &str) -> std::collections::HashMap<String, (f64, f64)> {
        read!(self, key, std::collections::HashMap<String, (f64, f64)>).unwrap_or_default()
    }

    pub fn pairs(&self, key: &str) -> Vec<(String, String)> {
        read!(self, key, std::collections::HashMap<String, String>)
            .map(|pairs| pairs.into_iter().collect())
            .unwrap_or_default()
    }
}

impl Snapshot {
    pub fn current() -> Self {
        Self {
            file: crate::database().and_then(|database| File::from_file(&database).ok()),
        }
    }
}

impl Watcher {
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            file: File::from_file(&self.database).ok(),
        }
    }
}
