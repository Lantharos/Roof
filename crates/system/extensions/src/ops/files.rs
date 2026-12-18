use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::Path;

use serde_json::{Value, json};

const WRITABLE_BY_OTHERS: u32 = 0o022;
const MOST_TEXT: u64 = 16 * 1024 * 1024;

fn read_regular(path: &str) -> std::io::Result<String> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    if meta.len() > MOST_TEXT {
        return Err(ErrorKind::FileTooLarge.into());
    }
    std::io::read_to_string(file)
}

pub fn read(path: &str) -> Value {
    match read_regular(path) {
        Ok(text) => Value::String(text),
        Err(_) => Value::Null,
    }
}

pub fn toml(path: &str) -> Value {
    let parsed = read_regular(path)
        .map_err(|error| error.to_string())
        .and_then(|text| toml::from_str::<Value>(&text).map_err(|error| error.to_string()));
    match parsed {
        Ok(document) => json!({ "document": document }),
        Err(error) => json!({ "error": error }),
    }
}

pub fn kind(path: &str) -> Value {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return Value::Null;
    };
    let kind = metadata.file_type();
    Value::from(if kind.is_dir() {
        "folder"
    } else if kind.is_file() {
        "file"
    } else if kind.is_symlink() {
        "link"
    } else {
        "other"
    })
}

pub fn folders(path: &str) -> Value {
    let Ok(entries) = fs::read_dir(path) else {
        return json!([]);
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    json!(names)
}

pub fn files(path: &str, ending: &str) -> Value {
    let Ok(entries) = fs::read_dir(path) else {
        return json!([]);
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(ending))
        .collect();
    names.sort();
    json!(names)
}

pub fn system_only(path: &str, file: bool) -> bool {
    let held = |path: &Path, file: bool| {
        fs::symlink_metadata(path).is_ok_and(|metadata| {
            let kind = metadata.file_type();
            (if file { kind.is_file() } else { kind.is_dir() })
                && metadata.uid() == 0
                && metadata.mode() & WRITABLE_BY_OTHERS == 0
        })
    };
    let path = Path::new(path);
    let folders = if file {
        if !held(path, true) {
            return false;
        }
        path.parent()
    } else {
        Some(path)
    };
    folders.is_some_and(|folder| folder.ancestors().all(|folder| held(folder, false)))
}

pub fn resolve(path: &str) -> Value {
    fs::canonicalize(path)
        .ok()
        .and_then(|path| path.into_os_string().into_string().ok())
        .map_or(Value::Null, Value::String)
}

pub fn make_folder(path: &str) -> Result<(), String> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .map_err(|error| error.to_string())
}

pub fn remove(path: &str) -> Result<(), String> {
    let removed = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    };
    removed.map_err(|error| error.to_string())
}

pub fn copy(from: &str, to: &str) -> Result<(), String> {
    fs::copy(from, to)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub fn write_whole(path: &str, contents: &[u8]) -> Result<(), String> {
    let path = Path::new(path);
    let folder = path.parent().ok_or("a file needs a folder")?;
    let temporary = folder.join(uuid::Uuid::new_v4().to_string());
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temporary)
        .map_err(|error| error.to_string())?;
    let written = file
        .write_all(contents)
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written.map_err(|error| error.to_string())
}

pub fn mime(path: &str) -> Value {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return Value::Null;
    };
    let mut head = [0u8; 4];
    let read = File::open(path)
        .and_then(|mut file| std::io::Read::read(&mut file, &mut head))
        .unwrap_or(0);
    json!({
        "folder": metadata.is_dir(),
        "file": metadata.is_file(),
        "executable": metadata.mode() & 0o111 != 0,
        "elf": read == 4 && head == *b"\x7fELF",
        "script": read >= 2 && head[..2] == *b"#!",
    })
}

fn picked_folder(parent: &File, name: &str) -> std::io::Result<File> {
    use rustix::fs::{Mode, OFlags, mkdirat, openat};
    match mkdirat(parent, name, Mode::RWXU) {
        Ok(()) | Err(rustix::io::Errno::EXIST) => (),
        Err(error) => return Err(error.into()),
    }
    Ok(openat(
        parent,
        name,
        OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?
    .into())
}

fn copy_picked(source: &Path, parent: &File, name: &Path, limit: u64) -> std::io::Result<bool> {
    use rustix::fs::{Mode, OFlags, openat};
    use std::io::Read;
    let input = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(source)?;
    let info = input.metadata()?;
    if !info.is_file() || info.len() > limit {
        return Ok(false);
    }
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut file = File::from(openat(parent, name, flags, Mode::RUSR | Mode::WUSR)?);
    std::io::copy(&mut input.take(limit), &mut file)?;
    Ok(true)
}

pub fn pick(paths: Vec<String>, data: String, kind: String) -> std::io::Result<Vec<String>> {
    let root = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(&data)?;
    let target = picked_folder(&root, "picked")?;
    let mut result = Vec::new();
    for source in paths {
        let source = Path::new(&source);
        let id = uuid::Uuid::new_v4().to_string();
        let mut name = Path::new(&id).to_owned();
        if kind == "folder" {
            let folder = picked_folder(&target, &id)?;
            let mut count = 0;
            for entry in fs::read_dir(source)? {
                let entry = entry?;
                if entry.file_type()?.is_file()
                    && copy_picked(
                        &entry.path(),
                        &folder,
                        Path::new(&entry.file_name()),
                        8 << 20,
                    )?
                {
                    count += 1;
                    if count == 32 {
                        break;
                    }
                }
            }
        } else {
            if let Some(ext) = source.extension() {
                name.set_extension(ext);
            }
            if !copy_picked(
                source,
                &target,
                &name,
                if kind == "text" { 1 << 20 } else { u64::MAX },
            )? {
                continue;
            }
        }
        result.push(
            Path::new(&data)
                .join("picked")
                .join(name)
                .to_string_lossy()
                .into_owned(),
        );
    }
    Ok(result)
}
