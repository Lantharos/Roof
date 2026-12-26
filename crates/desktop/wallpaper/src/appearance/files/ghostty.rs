use std::env;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use tones::palette::{Colors, Scheme};

use super::blocks::{Block, Comment, keep, keep_blocks};

pub(super) const PROGRAM: &str = "ghostty";
const LIGHT: &str = "Roof Light";
const DARK: &str = "Roof Dark";
const CONFIGS: [&str; 2] = ["config.ghostty", "config"];

fn installed() -> bool {
    env::var_os("PATH")
        .is_some_and(|path| env::split_paths(&path).any(|folder| folder.join(PROGRAM).is_file()))
}

fn theme(terminal: &Colors) -> String {
    let named = [
        ("background", "background"),
        ("foreground", "foreground"),
        ("cursor-color", "cursor"),
        ("cursor-text", "cursorText"),
        ("selection-background", "selectionBackground"),
        ("selection-foreground", "selectionForeground"),
    ]
    .map(|(key, name)| format!("{key} = {}\n", terminal[name]));
    let palette = (0..16).map(|index| {
        let color = &terminal[&format!("color{index}")];
        format!("palette = {index}={color}\n")
    });
    named.into_iter().chain(palette).collect()
}

fn include(contents: Option<String>) -> [Block; 1] {
    [Block {
        name: "Roof wallpaper colors",
        comment: Comment::Hash,
        contents,
    }]
}

fn reload() -> io::Result<()> {
    Command::new("pkill")
        .args(["--signal", "USR2", "--exact", PROGRAM])
        .stdin(Stdio::null())
        .status()
        .map(drop)
}

pub(super) fn apply(folder: &Path, light: &Scheme, dark: &Scheme) -> io::Result<bool> {
    if !installed() {
        return Ok(false);
    }
    let configs = CONFIGS.map(|name| folder.join(name));
    let config = configs
        .iter()
        .find(|path| path.exists())
        .unwrap_or(&configs[0]);
    let themes = folder.join("themes");
    let changed = [
        keep(&themes.join(LIGHT), Some(&theme(&light.terminal)))?,
        keep(&themes.join(DARK), Some(&theme(&dark.terminal)))?,
        keep_blocks(
            config,
            &include(Some(format!("theme = light:{LIGHT},dark:{DARK}\n"))),
        )?,
    ];
    let changed = changed.contains(&true);
    if changed {
        reload()?;
    }
    Ok(changed)
}

pub(super) fn remove(folder: &Path) -> io::Result<bool> {
    let mut changed = false;
    for config in CONFIGS {
        changed |= keep_blocks(&folder.join(config), &include(None))?;
    }
    for theme in [LIGHT, DARK] {
        changed |= keep(&folder.join("themes").join(theme), None)?;
    }
    if changed {
        reload()?;
    }
    Ok(changed)
}
