use std::path::{Path, PathBuf};

use status::folders;

pub(crate) fn stem(template: &str) -> PathBuf {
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
    let path = Path::new(&name);
    if path.is_absolute() {
        path.to_owned()
    } else {
        folders::special("VIDEOS").join(path)
    }
}
