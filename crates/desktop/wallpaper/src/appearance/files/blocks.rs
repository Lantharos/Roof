use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

pub(super) enum Comment {
    Css,
    Hash,
}

pub(super) struct Block {
    pub(super) name: &'static str,
    pub(super) comment: Comment,
    pub(super) contents: Option<String>,
}

impl Block {
    fn markers(&self) -> [String; 2] {
        let start = format!(
            "{}: generated, edits inside this block are replaced",
            self.name
        );
        [start, format!("End of {}", self.name)].map(|text| match self.comment {
            Comment::Css => format!("/* {text} */"),
            Comment::Hash => format!("# {text}"),
        })
    }

    fn take_out(&self, text: &mut String) {
        let [start, end] = self.markers();
        let Some(from) = text.find(&start) else {
            return;
        };
        let Some(length) = text[from..].find(&end) else {
            return;
        };
        let mut to = from + length + end.len();
        to += text[to..]
            .bytes()
            .take(2)
            .take_while(|byte| *byte == b'\n')
            .count();
        text.replace_range(from..to, "");
    }
}

fn read(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn save(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let partial = target.with_added_extension("partial");
    fs::write(&partial, text)?;
    if let Ok(current) = fs::metadata(&target) {
        fs::set_permissions(&partial, current.permissions())?;
    }
    fs::rename(partial, target)
}

/// Makes the file hold this text, or removes it, and says whether that changed
/// anything.
pub(super) fn keep(path: &Path, text: Option<&str>) -> io::Result<bool> {
    let current = read(path)?;
    if current.as_deref() == text {
        return Ok(false);
    }
    match text {
        Some(text) => save(path, text)?,
        None => fs::remove_file(path)?,
    }
    Ok(true)
}

/// Puts the generated blocks at the top of a file people also edit themselves,
/// and leaves the rest of it alone.
pub(super) fn keep_blocks(path: &Path, blocks: &[Block]) -> io::Result<bool> {
    let mut rest = read(path)?.unwrap_or_default();
    for block in blocks {
        block.take_out(&mut rest);
    }
    let mut parts: Vec<String> = blocks
        .iter()
        .filter_map(|block| {
            let [start, end] = block.markers();
            Some(format!("{start}\n{}{end}\n", block.contents.as_ref()?))
        })
        .collect();
    if !rest.trim().is_empty() {
        parts.push(rest);
    }
    let text = parts.join("\n");
    keep(path, Some(text.as_str()).filter(|text| !text.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(contents: Option<&str>) -> Block {
        Block {
            name: "Roof wallpaper colors",
            comment: Comment::Css,
            contents: contents.map(str::to_owned),
        }
    }

    #[test]
    fn a_block_comes_and_goes_without_touching_what_someone_wrote() {
        let folder = std::env::temp_dir().join(format!("roof-blocks-{}", std::process::id()));
        let path = folder.join("gtk.css");
        let own = "window { color: red; }\n";
        save(&path, own).unwrap();

        assert!(keep_blocks(&path, &[block(Some("a {}\n"))]).unwrap());
        assert!(keep_blocks(&path, &[block(Some("b {}\n"))]).unwrap());
        assert!(!keep_blocks(&path, &[block(Some("b {}\n"))]).unwrap());
        let written = fs::read_to_string(&path).unwrap();
        assert!(written.contains("b {}") && !written.contains("a {}") && written.ends_with(own));

        assert!(keep_blocks(&path, &[block(None)]).unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), own);
        fs::remove_dir_all(folder).unwrap();
    }
}
