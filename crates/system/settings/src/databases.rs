use std::env;
use std::path::{Path, PathBuf};

use gvdb::read::File;

pub(crate) const POLICY_FOLDER: &str = "/etc/dconf/db";
const POLICY: &str = "/etc/dconf/db/luft_policy";

#[derive(Default)]
pub(crate) struct Databases {
    policy: Option<File<'static>>,
    own: Option<File<'static>>,
}

impl Databases {
    pub(crate) fn open() -> Self {
        Self {
            policy: File::from_file(Path::new(POLICY)).ok(),
            own: own_folder().and_then(|folder| File::from_file(&folder.join("user")).ok()),
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &File<'static>> {
        self.policy.iter().chain(&self.own)
    }
}

pub(crate) fn own_folder() -> Option<PathBuf> {
    Some(config_folder()?.join("dconf"))
}

pub(crate) fn config_folder() -> Option<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")))?;
    Some(config)
}
