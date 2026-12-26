use std::collections::HashSet;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

const DEFAULT_DATA_FOLDERS: &str = "/usr/local/share:/usr/share";
const SESSIONS: &str = "wayland-sessions";
const GROUP: &str = "[Desktop Entry]";
const LUFT: &str = "luft";

/// A desktop someone can sign in to, from the `wayland-sessions` entries
/// installed on the system.
struct Session {
    id: String,
    name: String,
    exec: String,
    desktop_names: String,
}

impl Session {
    fn parse(id: &str, text: &str) -> Option<Self> {
        let entry = entry(text);
        let get = |key: &str| {
            entry
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.as_str())
        };
        if get("Hidden") == Some("true") || get("NoDisplay") == Some("true") {
            return None;
        }
        if get("TryExec").is_some_and(|program| !runnable(program)) {
            return None;
        }
        let exec = without_field_codes(get("Exec")?);
        let desktop_names: Vec<&str> = get("DesktopNames")
            .unwrap_or_default()
            .split(';')
            .filter(|name| !name.is_empty())
            .collect();
        Some(Self {
            id: id.into(),
            name: get("Name").unwrap_or(id).into(),
            desktop_names: if desktop_names.is_empty() {
                id.into()
            } else {
                desktop_names.join(":")
            },
            exec,
        })
    }

    /// Luft's own session reads the person's profile by itself, others get it from a login shell.
    fn command(&self) -> String {
        if self.id == LUFT {
            return self.exec.clone();
        }
        let quoted = self.exec.replace('\'', r"'\''");
        format!("/bin/sh -l -c 'exec {quoted}'")
    }

    fn json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "command": ["systemd-cat", format!("--identifier={}", self.id), self.command()],
            "environment": [
                "XDG_SESSION_TYPE=wayland",
                format!("XDG_SESSION_DESKTOP={}", self.id),
                format!("XDG_CURRENT_DESKTOP={}", self.desktop_names),
            ],
        })
    }
}

/// Every session installed, by name, each with the command and environment
/// greetd starts it with.
pub(super) fn installed() -> Value {
    let mut seen = HashSet::new();
    let mut sessions = Vec::new();
    for folder in data_folders() {
        for (id, path) in desktop_files(&folder.join(SESSIONS)) {
            if seen.insert(id.clone()) {
                let text = fs::read_to_string(&path).unwrap_or_default();
                sessions.extend(Session::parse(&id, &text));
            }
        }
    }
    sessions.sort_by(|a, b| a.name.cmp(&b.name));
    Value::Array(sessions.iter().map(Session::json).collect())
}

fn entry(text: &str) -> Vec<(String, String)> {
    let mut inside = false;
    let mut keys = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == GROUP;
        } else if inside && let Some((key, value)) = line.split_once('=') {
            keys.push((key.trim().to_owned(), value.trim().to_owned()));
        }
    }
    keys
}

fn without_field_codes(exec: &str) -> String {
    let mut out = String::with_capacity(exec.len());
    let mut characters = exec.chars();
    while let Some(character) = characters.next() {
        if character != '%' {
            out.push(character);
        } else if let Some('%') = characters.next() {
            out.push('%');
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn runnable(program: &str) -> bool {
    let executable = |path: &Path| {
        fs::metadata(path)
            .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
    };
    if program.starts_with('/') {
        return executable(Path::new(program));
    }
    env::var_os("PATH")
        .is_some_and(|path| env::split_paths(&path).any(|folder| executable(&folder.join(program))))
}

fn data_folders() -> Vec<PathBuf> {
    let value = env::var_os("XDG_DATA_DIRS")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_DATA_FOLDERS.into());
    env::split_paths(&value)
        .filter(|path| !path.as_os_str().is_empty())
        .collect()
}

fn desktop_files(folder: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<_> = entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let id = path
                .file_name()?
                .to_str()?
                .strip_suffix(".desktop")?
                .to_owned();
            Some((id, path))
        })
        .collect();
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_the_desktop_entry_group() {
        let text = "[Desktop Entry]\nName[de]=Luft Sitzung\nName = Luft\nExec=/usr/bin/luft-session --wayland %U 100%%\nDesktopNames=Luft;GNOME;\n\n[Desktop Action Safe]\nName=Safe mode\n";
        let session = Session::parse("luft", text).unwrap();
        assert_eq!(session.name, "Luft");
        assert_eq!(session.command(), "/usr/bin/luft-session --wayland 100%");
        assert_eq!(session.desktop_names, "Luft:GNOME");
    }

    #[test]
    fn starts_other_desktops_from_a_login_shell() {
        let text = "[Desktop Entry]\nExec=env NAME='a b' sway\n";
        assert_eq!(
            Session::parse("sway", text).unwrap().command(),
            r"/bin/sh -l -c 'exec env NAME='\''a b'\'' sway'"
        );
    }

    #[test]
    fn skips_hidden_and_missing_sessions() {
        assert!(
            Session::parse("old", "[Desktop Entry]\nName=Old\nExec=old\nHidden=true\n").is_none()
        );
        assert!(
            Session::parse(
                "gone",
                "[Desktop Entry]\nExec=gone\nTryExec=/nonexistent/gone\n"
            )
            .is_none()
        );
    }
}
