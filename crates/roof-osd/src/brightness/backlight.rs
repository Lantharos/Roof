use std::fs;
use std::path::{Path, PathBuf};

use zbus::Connection;

const ROOT: &str = "/sys/class/backlight";
const INTERNAL: [&str; 3] = ["eDP", "LVDS", "DSI"];
const PREFERENCE: [&str; 3] = ["firmware", "platform", "raw"];
const LOGIN: &str = "org.freedesktop.login1";
const SESSION: &str = "/org/freedesktop/login1/session/auto";
const SESSION_INTERFACE: &str = "org.freedesktop.login1.Session";

pub(super) struct Backlight {
    name: String,
    folder: PathBuf,
    pub(super) most: u32,
    written: u32,
}

pub(super) fn internal(output: &str) -> bool {
    INTERNAL.iter().any(|kind| output.starts_with(kind))
}

pub(super) fn find(output: &str) -> Option<Backlight> {
    discover(Path::new(ROOT), output)
}

fn discover(root: &Path, output: &str) -> Option<Backlight> {
    let mut found: Vec<(usize, Backlight)> = fs::read_dir(root)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let folder = entry.path();
            let kind = fs::read_to_string(folder.join("type")).ok()?;
            let rank = PREFERENCE
                .iter()
                .position(|preferred| *preferred == kind.trim())?;
            let raw = rank == PREFERENCE.len() - 1;
            if raw && !belongs_to(&folder, output) {
                return None;
            }
            let backlight =
                Backlight::open(entry.file_name().to_string_lossy().into_owned(), folder)?;
            Some((rank, backlight))
        })
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().next().map(|(_, backlight)| backlight)
}

fn belongs_to(folder: &Path, output: &str) -> bool {
    fs::canonicalize(folder.join("device"))
        .ok()
        .and_then(|device| Some(device.file_name()?.to_string_lossy().into_owned()))
        .is_some_and(|connector| connector.ends_with(&format!("-{output}")))
}

fn number(path: &Path) -> Option<u32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

impl Backlight {
    fn open(name: String, folder: PathBuf) -> Option<Self> {
        let most = number(&folder.join("max_brightness")).filter(|&most| most > 0)?;
        let written = number(&folder.join("brightness"))?;
        Some(Self {
            name,
            folder,
            most,
            written,
        })
    }

    pub(super) fn current(&self) -> u32 {
        number(&self.folder.join("brightness")).unwrap_or(self.written)
    }

    pub(super) fn relative(&self, level: u32) -> f64 {
        f64::from(level) / f64::from(self.most)
    }

    pub(super) fn moved_elsewhere(&self) -> Option<u32> {
        let current = self.current();
        (current != self.written).then_some(current)
    }

    pub(super) fn adopt(&mut self, level: u32) {
        self.written = level;
    }

    pub(super) fn written(&self) -> u32 {
        self.written
    }

    pub(super) fn absolute(&self, brightness: f64) -> u32 {
        (f64::from(self.most) * brightness.clamp(0.0, 1.0)).round() as u32
    }

    pub(super) fn set(&mut self, system: &Connection, brightness: f64) {
        let level = self.absolute(brightness);
        if level == self.written {
            return;
        }
        self.written = level;
        let asked = zbus::block_on(system.call_method(
            Some(LOGIN),
            SESSION,
            Some(SESSION_INTERFACE),
            "SetBrightness",
            &("backlight", self.name.as_str(), level),
        ));
        if let Err(error) = asked {
            eprintln!("roof-osd: the backlight didn't change: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::discover;

    fn backlight(root: &std::path::Path, name: &str, kind: &str, device: Option<&str>) {
        let folder = root.join("class").join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("type"), format!("{kind}\n")).unwrap();
        fs::write(folder.join("max_brightness"), "100\n").unwrap();
        fs::write(folder.join("brightness"), "40\n").unwrap();
        if let Some(device) = device {
            let connector = root.join("devices").join(device);
            fs::create_dir_all(&connector).unwrap();
            symlink(&connector, folder.join("device")).unwrap();
        }
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("roof-osd-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn firmware_wins_over_platform_and_raw() {
        let root = scratch("ranked");
        backlight(&root, "intel_backlight", "raw", Some("card1-eDP-1"));
        backlight(&root, "acpi_video0", "firmware", None);
        backlight(&root, "dell_backlight", "platform", None);
        let found = discover(&root.join("class"), "eDP-1").unwrap();
        assert_eq!(found.name, "acpi_video0");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn raw_backlights_only_light_their_own_panel() {
        let root = scratch("raw");
        backlight(&root, "intel_backlight", "raw", Some("card1-eDP-1"));
        assert!(discover(&root.join("class"), "eDP-2").is_none());
        let found = discover(&root.join("class"), "eDP-1").unwrap();
        assert_eq!(
            (found.name.as_str(), found.most, found.written),
            ("intel_backlight", 100, 40)
        );
        fs::remove_dir_all(root).unwrap();
    }
}
