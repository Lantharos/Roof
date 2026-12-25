use std::path::Path;
use std::process::Command;
use std::thread;

use feeds::Notifier;
use gio::prelude::*;
use gio::{Cancellable, File, FileCopyFlags, FileQueryInfoFlags, FileType, IOErrorEnum};
use i18n::t;
use serde::Deserialize;

const NO_FOLLOW: FileQueryInfoFlags = FileQueryInfoFlags::NOFOLLOW_SYMLINKS;

#[derive(Deserialize)]
struct Transfer {
    uris: Vec<String>,
    folder: String,
    cut: bool,
    output: Option<u32>,
    point: Option<[f64; 2]>,
}

pub(super) fn start(json: &str, notifier: Notifier) -> bool {
    let Ok(task) = serde_json::from_str::<Transfer>(json) else {
        return false;
    };
    thread::Builder::new()
        .name("shell-transfer".into())
        .spawn(move || {
            let folder = File::for_uri(&task.folder);
            let mut added = Vec::new();
            for uri in task.uris {
                match bring(&File::for_uri(&uri), &folder, task.cut) {
                    Ok(Some(destination)) => added.push(destination.uri().to_string()),
                    Ok(None) => (),
                    Err(error) => {
                        let _ = Command::new("notify-send")
                            .args([
                                "--",
                                &t!(crate::L10N, "desktop-icons-copy-failed"),
                                error.message(),
                            ])
                            .status();
                        break;
                    }
                }
            }
            if let Some(output) = task.output
                && !added.is_empty()
            {
                notifier.announce(
                    "desktop-added",
                    serde_json::json!({"output": output, "uris": added, "point": task.point})
                        .to_string(),
                );
            }
        })
        .is_ok()
}

fn bring(source: &File, folder: &File, cut: bool) -> Result<Option<File>, glib::Error> {
    if source.equal(folder)
        || folder.has_prefix(source)
        || cut && source.parent().is_some_and(|parent| parent.equal(folder))
    {
        return Ok(None);
    }
    let Some(name) = source.basename() else {
        return Ok(None);
    };
    let directory = source.query_file_type(NO_FOLLOW, Cancellable::NONE) == FileType::Directory;
    if directory
        && let (Some(from), Some(to)) = (source.path(), folder.path())
        && std::fs::canonicalize(&to)
            .is_ok_and(|dest| dest.starts_with(std::fs::canonicalize(&from).unwrap_or(from)))
    {
        return Ok(None);
    }
    let destination = free_child(folder, &name, directory)?;
    transfer(source, &destination, cut)?;
    Ok(Some(destination))
}

fn transfer(source: &File, destination: &File, cut: bool) -> Result<(), glib::Error> {
    if cut {
        match source.move_(
            destination,
            FileCopyFlags::NOFOLLOW_SYMLINKS,
            Cancellable::NONE,
            None,
        ) {
            Err(error) if error.matches(IOErrorEnum::WouldRecurse) => (),
            result => return result,
        }
    }
    if source.query_file_type(NO_FOLLOW, Cancellable::NONE) != FileType::Directory {
        return source.copy(
            destination,
            FileCopyFlags::NOFOLLOW_SYMLINKS | FileCopyFlags::ALL_METADATA,
            Cancellable::NONE,
            None,
        );
    }
    destination.make_directory(Cancellable::NONE)?;
    for child in source.enumerate_children("standard::name", NO_FOLLOW, Cancellable::NONE)? {
        let name = child?.name();
        transfer(&source.child(&name), &destination.child(&name), cut)?;
    }
    if cut {
        source.delete(Cancellable::NONE)?;
    }
    Ok(())
}

fn free_child(folder: &File, name: &Path, directory: bool) -> Result<File, glib::Error> {
    let mut candidate = folder.child(name);
    let mut number = 1;
    loop {
        match candidate.query_info("standard::type", NO_FOLLOW, Cancellable::NONE) {
            Err(error) if error.matches(IOErrorEnum::NotFound) => return Ok(candidate),
            Err(error) => return Err(error),
            Ok(_) => {}
        }
        number += 1;
        let stem = if directory {
            name.as_os_str()
        } else {
            name.file_stem().unwrap_or(name.as_os_str())
        };
        let mut next = stem.to_owned();
        next.push(format!(" ({number})"));
        if !directory && let Some(ext) = name.extension() {
            next.push(".");
            next.push(ext);
        }
        candidate = folder.child(next);
    }
}
