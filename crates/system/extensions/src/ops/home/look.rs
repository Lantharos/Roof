use std::path::{Path, PathBuf};

use gio::prelude::*;

const SYMBOL: &str = "standard::symbolic-icon";
const SIZES: [&str; 4] = ["large", "x-large", "xx-large", "normal"];
const ATTRIBUTES: &str = "standard::symbolic-icon,thumbnail::*";

#[derive(Default)]
pub struct Look {
    pub symbols: Vec<String>,
    pub thumbnail: Option<PathBuf>,
}

pub fn of(path: &Path) -> Look {
    let file = gio::Vfs::local().file_for_path(path);
    let Ok(info) = file.query_info(
        ATTRIBUTES,
        gio::FileQueryInfoFlags::NONE,
        gio::Cancellable::NONE,
    ) else {
        return Look::default();
    };
    Look {
        symbols: symbols(&info),
        thumbnail: SIZES.iter().find_map(|size| thumbnail(&info, size)),
    }
}

fn symbols(info: &gio::FileInfo) -> Vec<String> {
    info.attribute_object(SYMBOL)
        .and_downcast::<gio::ThemedIcon>()
        .map(|icon| {
            icon.names()
                .iter()
                .filter_map(|name| name.strip_suffix("-symbolic"))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn thumbnail(info: &gio::FileInfo, size: &str) -> Option<PathBuf> {
    info.boolean(&format!("thumbnail::is-valid-{size}"))
        .then(|| info.attribute_byte_string(&format!("thumbnail::path-{size}")))
        .flatten()
        .map(PathBuf::from)
}
