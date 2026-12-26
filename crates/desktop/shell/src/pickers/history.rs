use std::io::{BufWriter, Cursor};
use std::sync::Arc;

use image::{ImageFormat, ImageReader, Limits};
use serde::Serialize;
use serde_json::{Value, json};
use tempfile::NamedTempFile;

pub(super) const COPIED: &str = "x-special/gnome-copied-files";
pub(super) const URIS: &str = "text/uri-list";
pub(super) const TEXT: [&str; 4] = [
    "text/plain;charset=utf-8",
    "text/plain",
    "UTF8_STRING",
    "STRING",
];
const IMAGES: [&str; 3] = ["image/png", "image/jpeg", "image/webp"];
const IMAGE_LIMIT: usize = 8;
const HISTORY_LIMIT: usize = 25;
const HISTORY_BYTES: usize = 128 << 20;
const SHOWN_CHARACTERS: usize = 1000;
const KDE_CUT: &str = "application/x-kde-cutselection";

pub(super) fn preferred(mimes: &[String]) -> Option<&'static str> {
    if mimes.iter().any(|mime| {
        matches!(
            mime.as_str(),
            "x-kde-passwordManagerHint"
                | "application/x-kde-passwordManagerHint"
                | "application/x-keepassxc"
                | "application/x-1password"
        )
    }) {
        return None;
    }
    [COPIED, URIS]
        .into_iter()
        .chain(TEXT)
        .chain(IMAGES)
        .find(|mime| mimes.iter().any(|item| item == mime))
}

pub(super) fn limit(mime: &str) -> u64 {
    if matches!(mime, COPIED | URIS) {
        1 << 20
    } else {
        16 << 20
    }
}

/// Whether KDE's file manager offers these files to be moved.
pub(super) fn cut(mimes: &[String]) -> bool {
    mimes.iter().any(|mime| mime == KDE_CUT)
}

/// Whether the contents outlive the app they came from. File managers empty the clipboard once
/// cut files are pasted, and those have moved by then.
pub(super) fn lasting(contents: &Contents) -> bool {
    !contents
        .iter()
        .any(|(mime, bytes)| *mime == COPIED && bytes.starts_with(b"cut\n"))
}

#[derive(Serialize)]
pub(super) struct Files {
    pub cut: bool,
    pub uris: Vec<String>,
}

impl Files {
    pub fn contents(&self) -> Contents {
        let action = if self.cut { "cut" } else { "copy" };
        vec![
            (
                COPIED,
                format!("{action}\n{}", self.uris.join("\n"))
                    .into_bytes()
                    .into(),
            ),
            (
                URIS,
                format!("{}\r\n", self.uris.join("\r\n"))
                    .into_bytes()
                    .into(),
            ),
        ]
    }
}

pub(super) type Contents = Vec<(&'static str, Arc<[u8]>)>;

pub(super) fn plain(text: String) -> Contents {
    let bytes: Arc<[u8]> = text.into_bytes().into();
    TEXT.map(|mime| (mime, bytes.clone())).into()
}

pub(super) fn words(contents: &Contents) -> Option<&str> {
    let (mime, bytes) = contents.first()?;
    TEXT.contains(mime)
        .then(|| std::str::from_utf8(bytes).ok())
        .flatten()
}

pub(super) enum Payload {
    Entry(Entry),
    Files(Files),
}

impl Payload {
    pub fn decode(mime: &'static str, bytes: Vec<u8>) -> Option<Self> {
        if bytes.is_empty() || bytes.len() as u64 > limit(mime) {
            return None;
        }
        if TEXT.contains(&mime) {
            let text = String::from_utf8_lossy(&bytes);
            if text.trim().is_empty() {
                return None;
            }
            return Some(Self::Entry(Entry::text(text.into_owned())));
        }
        if matches!(mime, COPIED | URIS) {
            let text = std::str::from_utf8(&bytes).ok()?;
            let mut lines = text.lines();
            let cut = mime == COPIED && lines.next() == Some("cut");
            let uris = lines
                .filter(|uri| !uri.is_empty() && !uri.starts_with('#'))
                .map(String::from)
                .collect();
            return Some(Self::Files(Files { cut, uris }));
        }
        let mut reader =
            ImageReader::with_format(Cursor::new(&bytes), ImageFormat::from_mime_type(mime)?);
        let mut limits = Limits::default();
        limits.max_alloc = Some(128 << 20);
        limits.max_image_height = Some(16384);
        limits.max_image_width = Some(16384);
        reader.limits(limits);
        let image = reader.decode().ok()?;
        let preview = tempfile::Builder::new()
            .suffix(".png")
            .tempfile_in(std::env::var_os("XDG_RUNTIME_DIR")?)
            .ok()?;
        let mut writer = BufWriter::new(preview.as_file());
        image
            .thumbnail(776, 256)
            .write_to(&mut writer, ImageFormat::Png)
            .ok()?;
        writer.into_inner().ok()?;
        Some(Self::Entry(Entry {
            id: 0,
            contents: vec![(mime, bytes.into())],
            preview: Some(Preview {
                width: image.width(),
                height: image.height(),
                file: preview,
            }),
        }))
    }
}

struct Preview {
    width: u32,
    height: u32,
    file: NamedTempFile,
}

pub(super) struct Entry {
    id: u64,
    pub contents: Contents,
    preview: Option<Preview>,
}

impl Entry {
    pub fn text(text: String) -> Self {
        Self {
            id: 0,
            contents: plain(text),
            preview: None,
        }
    }

    fn describe(&self) -> Value {
        match &self.preview {
            Some(preview) => {
                json!({"id":self.id,"kind":"image","width":preview.width,"height":preview.height,"src":preview.file.path()})
            }
            None => {
                let text = words(&self.contents).unwrap_or_default();
                let shown: String = text.chars().take(SHOWN_CHARACTERS).collect();
                json!({"id":self.id,"kind":"text","text":shown})
            }
        }
    }
}

#[derive(Default)]
pub(super) struct History {
    entries: Vec<Entry>,
    next_id: u64,
}

impl History {
    pub fn add(&mut self, mut entry: Entry) {
        if let Some(existing) = self
            .entries
            .iter()
            .position(|item| item.contents == entry.contents)
        {
            entry = self.entries.remove(existing);
        } else {
            self.next_id += 1;
            entry.id = self.next_id;
        }
        self.entries.insert(0, entry);
        self.entries.truncate(HISTORY_LIMIT);
        if let Some((index, _)) = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, item)| item.preview.is_some())
            .nth(IMAGE_LIMIT)
        {
            self.entries.remove(index);
        }
        let mut held = 0;
        self.entries.retain(|entry| {
            held += entry.contents[0].1.len();
            held <= HISTORY_BYTES
        });
    }

    pub fn text(&self, id: u64) -> Option<String> {
        let entry = self.entries.iter().find(|entry| entry.id == id)?;
        words(&entry.contents).map(String::from)
    }

    pub fn select(&mut self, id: u64) -> Option<Contents> {
        let index = self.entries.iter().position(|entry| entry.id == id)?;
        let item = self.entries.remove(index);
        let bytes = item.contents.clone();
        self.entries.insert(0, item);
        Some(bytes)
    }

    pub fn remove(&mut self, id: Option<u64>) {
        self.entries
            .retain(|item| id.is_some_and(|id| item.id != id));
    }

    pub fn describe(&self) -> String {
        Value::Array(self.entries.iter().map(Entry::describe).collect()).to_string()
    }
}
