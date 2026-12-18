use std::path::{Component, Path, PathBuf};

use status::folders;

use crate::failure::Failure;

pub(crate) fn stem(template: &str) -> Result<PathBuf, Failure> {
    let now = folders::now();
    let mut name = String::new();
    let mut characters = template.chars();
    while let Some(character) = characters.next() {
        if character != '%' {
            name.push(character);
            continue;
        }
        match characters.next() {
            Some('d') => name.push_str(&now.date),
            Some('t') => name.push_str(&now.time),
            Some('%') | None => name.push('%'),
            Some(_) => {}
        }
    }
    if name.is_empty() || name.contains('\0') {
        return Err(Failure::WriteFailed("invalid file template".into()));
    }
    let path = Path::new(&name);
    let videos = folders::special("VIDEOS");
    let resolved = if path.is_absolute() {
        if !path.starts_with(&videos)
            || path
                .components()
                .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(Failure::WriteFailed("recording path outside videos".into()));
        }
        path.to_owned()
    } else {
        if !path
            .components()
            .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
        {
            return Err(Failure::WriteFailed("invalid recording path".into()));
        }
        videos.join(path)
    };
    if resolved.file_name().is_none() {
        return Err(Failure::WriteFailed("missing recording file name".into()));
    }
    Ok(resolved)
}
