mod archive;
mod look;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use roof_settings::Changes;
use serde::{Deserialize, Serialize};

pub(crate) use look::Unreadable;
use look::Values;

const THEME_FILE: &str = "theme.json";
const APPLIED: &str = ".applied";
const NAME_LENGTH: usize = 200;

#[derive(Deserialize, Serialize)]
struct Theme {
    name: String,
    #[serde(default)]
    settings: Values,
}

fn data_home() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".local/share")))
        .unwrap_or_default()
}

fn user_folder() -> PathBuf {
    data_home().join("luft/themes")
}

fn system_folders() -> Vec<PathBuf> {
    env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".into())
        .split(':')
        .filter(|dir| !dir.is_empty())
        .map(|dir| Path::new(dir).join("luft/themes"))
        .collect()
}

fn taken_ids() -> Vec<String> {
    system_folders()
        .into_iter()
        .chain([user_folder()])
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

fn free_id(name: &str) -> String {
    let slug = name
        .to_lowercase()
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let slug = if slug.is_empty() {
        "theme".to_owned()
    } else {
        slug
    };
    let taken = taken_ids();
    (1..)
        .map(|copy| {
            if copy == 1 {
                slug.clone()
            } else {
                format!("{slug}-{copy}")
            }
        })
        .find(|id| !taken.contains(id))
        .expect("some copy number is free")
}

fn readable(staging: &Path) -> Result<Theme, adler::Error> {
    let theme: Theme =
        serde_json::from_slice(&fs::read(staging.join(THEME_FILE))?).map_err(|_| Unreadable)?;
    let name = theme.name.trim();
    if name.is_empty() || name.len() > NAME_LENGTH {
        return Err(Unreadable.into());
    }
    look::validate(&theme.settings)?;
    Ok(Theme {
        name: name.to_owned(),
        settings: theme.settings,
    })
}

pub(crate) struct Imported {
    id: String,
    pub(crate) changes: Changes,
}

impl Imported {
    pub(crate) fn applied(&self) -> std::io::Result<()> {
        fs::write(user_folder().join(APPLIED), &self.id)
    }
}

pub(crate) fn import(archive: &Path) -> Result<Imported, adler::Error> {
    let folder = user_folder();
    fs::create_dir_all(&folder)?;
    let staging = folder.join(format!(".staging-{}", std::process::id()));
    fs::create_dir(&staging)?;
    let installed = install(archive, &folder, &staging);
    fs::remove_dir_all(&staging)?;
    let (id, theme) = installed?;
    Ok(Imported {
        id,
        changes: look::changes(&theme.settings),
    })
}

fn install(archive: &Path, folder: &Path, staging: &Path) -> Result<(String, Theme), adler::Error> {
    archive::unpack(archive, staging)?;
    let mut theme = readable(staging)?;
    archive::settle_wallpapers(staging, &theme.name, &mut theme.settings)?;
    let id = free_id(&theme.name);
    let home = folder.join(&id);
    fs::create_dir_all(&home)?;
    fs::write(home.join(THEME_FILE), serde_json::to_vec_pretty(&theme)?)?;
    Ok((id, theme))
}
