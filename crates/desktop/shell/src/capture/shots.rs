use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

use serde_json::{Value, json};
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

struct Taken {
    width: u32,
    height: u32,
}

fn take(targets: &[Target<'_>], pointer: bool, folder: &Path) -> HashMap<usize, Taken> {
    let _ = std::fs::create_dir_all(folder);
    let mut command = Command::new(screencast::program());
    for target in targets {
        command.args(target.arguments()).arg(target.id());
    }
    if pointer {
        command.arg("--cursor");
    }
    let output = command
        .arg("screenshot")
        .arg(folder)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output();
    let Ok(output) = output else {
        return HashMap::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace().map(str::parse::<u32>);
            let (Some(Ok(index)), Some(Ok(width)), Some(Ok(height))) =
                (words.next(), words.next(), words.next())
            else {
                return None;
            };
            Some((index as usize, Taken { width, height }))
        })
        .collect()
}

pub(crate) fn pictures(targets: &[Target<'_>], folder: &Path) -> Value {
    let plain_folder = folder.join("plain");
    let pointer_folder = folder.join("pointer");
    let (plain, pointer) = thread::scope(|scope| {
        let pointer = scope.spawn(|| take(targets, true, &pointer_folder));
        (
            take(targets, false, &plain_folder),
            pointer.join().unwrap_or_default(),
        )
    });
    let file =
        |folder: &Path, index: usize| -> OsString { folder.join(format!("{index}.png")).into() };
    let shots: serde_json::Map<String, Value> = targets
        .iter()
        .enumerate()
        .filter_map(|(index, target)| {
            let taken = plain.get(&index)?;
            Some((
                target.id().to_owned(),
                json!({
                    "plain": file(&plain_folder, index).to_string_lossy(),
                    "pointer": pointer
                        .contains_key(&index)
                        .then(|| file(&pointer_folder, index).to_string_lossy().into_owned()),
                    "width": taken.width,
                    "height": taken.height,
                }),
            ))
        })
        .collect();
    Value::Object(shots)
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
