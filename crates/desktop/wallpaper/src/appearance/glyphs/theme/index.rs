use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub(super) struct Index {
    groups: HashMap<String, HashMap<String, String>>,
}

impl Index {
    pub(super) fn read(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let mut groups: HashMap<String, HashMap<String, String>> = HashMap::new();
        let mut group = None;
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line
                .strip_prefix('[')
                .and_then(|line| line.strip_suffix(']'))
            {
                group = Some(name.to_owned());
                continue;
            }
            let (Some(group), Some((key, value))) = (&group, line.split_once('=')) else {
                continue;
            };
            groups
                .entry(group.clone())
                .or_default()
                .insert(key.trim().to_owned(), value.trim().to_owned());
        }
        Some(Self { groups })
    }

    fn value(&self, group: &str, key: &str) -> Option<&str> {
        self.groups.get(group)?.get(key).map(String::as_str)
    }

    pub(super) fn list(&self, key: &str) -> Vec<String> {
        self.value("Icon Theme", key)
            .map(|value| {
                value
                    .split(',')
                    .filter(|item| !item.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(super) fn subdir(&self, name: &str) -> Option<Subdir> {
        let integer = |key: &str| self.value(name, key)?.parse::<i32>().ok();
        let size = integer("Size")?;
        Some(Subdir {
            kind: match self.value(name, "Type") {
                Some("Fixed") => Kind::Fixed,
                Some("Scalable") => Kind::Scalable,
                _ => Kind::Threshold,
            },
            size,
            min_size: integer("MinSize").unwrap_or(size),
            max_size: integer("MaxSize").unwrap_or(size),
            threshold: integer("Threshold").unwrap_or(2),
            scale: integer("Scale").unwrap_or(1),
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Fixed,
    Scalable,
    Threshold,
}

#[derive(Clone, Copy)]
pub(super) struct Subdir {
    pub(super) kind: Kind,
    pub(super) size: i32,
    pub(super) min_size: i32,
    pub(super) max_size: i32,
    pub(super) threshold: i32,
    pub(super) scale: i32,
}

impl Subdir {
    pub(super) fn difference(&self, size: i32) -> i32 {
        let scaled_dir = self.size * self.scale;
        match self.kind {
            Kind::Fixed => (size - scaled_dir).abs(),
            Kind::Scalable if size < self.min_size * self.scale => {
                self.min_size * self.scale - size
            }
            Kind::Scalable if size > self.max_size * self.scale => {
                size - self.max_size * self.scale
            }
            Kind::Scalable => 0,
            Kind::Threshold => {
                let min = (self.size - self.threshold) * self.scale;
                let max = (self.size + self.threshold) * self.scale;
                if size < min {
                    min - size
                } else if size > max {
                    size - max
                } else {
                    0
                }
            }
        }
    }

    pub(super) fn beats(
        &self,
        difference: i32,
        other: &Self,
        other_difference: i32,
        size: i32,
    ) -> bool {
        if difference == 0 {
            if other_difference != 0 {
                return true;
            }
        } else {
            if self.size >= size && other.size < size {
                return true;
            }
            if self.size < size && other.size >= size {
                return false;
            }
            if difference != other_difference {
                return difference < other_difference;
            }
        }
        if (self.scale == 1) != (other.scale == 1) {
            return self.scale == 1;
        }
        if (self.kind == Kind::Scalable) != (other.kind == Kind::Scalable) {
            return other.kind == Kind::Scalable;
        }
        (size - self.size * self.scale).abs() <= (size - other.size * other.scale).abs()
    }
}
