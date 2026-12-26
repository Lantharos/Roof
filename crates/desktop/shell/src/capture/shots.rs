use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Map, Value, json};
use status::screencast;

#[derive(Clone, Copy)]
pub(crate) enum Target<'a> {
    Output(&'a str),
    Window(&'a str),
}

impl Target<'_> {
    fn arguments(self) -> [&'static str; 1] {
        match self {
            Self::Output(_) => ["--output"],
            Self::Window(_) => ["--window"],
        }
    }

    fn id(&self) -> &str {
        match self {
            Self::Output(id) | Self::Window(id) => id,
        }
    }
}

/// Takes a picture of every target, and one of the pointer on its own where it's over a target.
pub(crate) fn pictures(targets: &[Target<'_>], folder: &Path) -> Value {
    let _ = std::fs::create_dir_all(folder);
    let mut command = Command::new(screencast::program());
    for target in targets {
        command.args(target.arguments()).arg(target.id());
    }
    let output = command
        .arg("--cursor-metadata")
        .arg("screenshot")
        .arg(folder)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output();
    let Ok(output) = output else {
        return json!({});
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let numbers: Vec<i64> = line
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?;
            let [index, width, height, pointer @ ..] = numbers.as_slice() else {
                return None;
            };
            let target = targets.get(usize::try_from(*index).ok()?)?;
            let pointer = match pointer {
                [x, y, width, height] => json!({
                    "picture": folder.join(format!("{index}-pointer.png")),
                    "x": x,
                    "y": y,
                    "width": width,
                    "height": height,
                }),
                _ => Value::Null,
            };
            let shot = json!({
                "picture": folder.join(format!("{index}.png")),
                "pointer": pointer,
                "width": width,
                "height": height,
            });
            Some((target.id().to_owned(), shot))
        })
        .collect::<Map<_, _>>()
        .into()
}

pub(crate) fn single(target: Option<Target<'_>>, path: &Path) -> bool {
    let mut command = Command::new(screencast::program());
    if let Some(target) = target {
        command.args(target.arguments()).arg(target.id());
    }
    command
        .arg("screenshot")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
