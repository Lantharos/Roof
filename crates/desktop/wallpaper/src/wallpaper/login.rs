use std::env;
use std::fs::{self, File};
use std::io::Seek;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use image::codecs::jpeg::JpegEncoder;
use rustix::fs::{MemfdFlags, memfd_create};
use settings::Snapshot;
use wallpaper::Mode;
use zbus::Connection;

const DELAY: Duration = Duration::from_millis(1500);
const COPY_QUALITY: u8 = 95;
const SHUFFLE: &str = "/com/lantharos/luft/wallpaper-shuffle";
const LOCK_PICTURE: &str = "/com/lantharos/luft/lock-screen-picture";
const LOCK_PICTURE_SHOWN: &str = "/com/lantharos/luft/lock-screen-picture-shown";
const CENTER: (f64, f64) = (0.5, 0.5);

type Appearance = [(String, (f64, f64)); 2];

fn record() -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&env::var_os("HOME").unwrap_or_default()).join(".local/state"))
        .join("kestrel/login-wallpaper")
}

fn lock_picture(snapshot: &Snapshot) -> Option<String> {
    let picture = snapshot
        .text(LOCK_PICTURE)
        .filter(|picture| !picture.is_empty())?;
    if !picture.ends_with('/') {
        return Some(picture);
    }
    snapshot
        .text(LOCK_PICTURE_SHOWN)
        .filter(|shown| !shown.is_empty())
}

fn identity(appearance: &Appearance) -> Option<String> {
    appearance
        .iter()
        .map(|(uri, focus)| {
            let metadata = fs::metadata(settings::to_path(uri)?).ok()?;
            Some(format!(
                "{uri} {} {} ({}, {})",
                metadata.mtime(),
                metadata.size(),
                focus.0,
                focus.1
            ))
        })
        .collect::<Option<Vec<_>>>()
        .map(|lines| lines.join("\n"))
}

pub(crate) struct Login {
    wanted: Option<(Appearance, String)>,
    shuffling: String,
    due: Option<Instant>,
}

impl Login {
    pub(crate) fn new() -> Self {
        Self {
            wanted: None,
            shuffling: String::new(),
            due: None,
        }
    }

    pub(crate) fn follow(&mut self, snapshot: &Snapshot) {
        let lock = lock_picture(snapshot);
        let appearance: Appearance = match &lock {
            Some(picture) => [(picture.clone(), CENTER), (picture.clone(), CENTER)],
            None => Mode::ALL.map(|mode| (mode.picture(snapshot), mode.focus(snapshot))),
        };
        let shuffling = match lock {
            Some(_) => String::new(),
            None => snapshot.text(SHUFFLE).unwrap_or_default(),
        };
        let wanted = Some((appearance, shuffling));
        if wanted != self.wanted {
            self.wanted = wanted;
            self.due = Some(Instant::now() + DELAY);
        }
    }

    pub(crate) fn due(&self) -> Option<Instant> {
        self.due
    }

    pub(crate) fn send_if_due(&mut self) {
        if self.due.is_none_or(|due| due > Instant::now()) {
            return;
        }
        self.due = None;
        let Some((appearance, shuffling)) = self.wanted.clone() else {
            return;
        };
        let unchanged_shuffle = !shuffling.is_empty() && shuffling == self.shuffling;
        self.shuffling = shuffling;
        if unchanged_shuffle {
            return;
        }
        let Some(identity) = identity(&appearance) else {
            return;
        };
        let record = record();
        if fs::read_to_string(&record).is_ok_and(|sent| sent == identity) {
            return;
        }
        if let Err(error) = zbus::block_on(send(&appearance)) {
            if !matches!(&error, zbus::Error::MethodError(name, ..) if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown")
            {
                eprintln!("wallpaper: the login screen wallpaper was not updated: {error}");
            }
            return;
        }
        if let Some(folder) = record.parent() {
            let _ = fs::create_dir_all(folder);
        }
        let _ = fs::write(record, identity);
    }
}

/// The picture as a file the login screen can read, which only opens the most
/// common formats.
fn readable(path: &Path) -> Result<File, pictures::Error> {
    if pictures::is_common(path)? {
        return Ok(File::open(path)?);
    }
    let picture = pictures::decode(path)?.into_rgb8();
    let mut copy = File::from(memfd_create("wallpaper", MemfdFlags::CLOEXEC)?);
    picture.write_with_encoder(JpegEncoder::new_with_quality(&copy, COPY_QUALITY))?;
    copy.rewind()?;
    Ok(copy)
}

async fn send(appearance: &Appearance) -> zbus::Result<()> {
    let open = |uri: &str| {
        settings::to_path(uri)
            .ok_or_else(|| "it isn't a file".into())
            .and_then(|path| readable(&path))
            .map_err(|error| zbus::Error::Failure(format!("{uri} can't be read: {error}")))
    };
    let [(light, light_focus), (dark, dark_focus)] = appearance;
    let (light, dark) = (open(light)?, open(dark)?);
    Connection::system()
        .await?
        .call_method(
            Some("com.lantharos.Greeter1"),
            "/com/lantharos/Greeter1",
            Some("com.lantharos.Greeter1"),
            "SetAppearance",
            &(
                zbus::Fd::from(&light),
                *light_focus,
                zbus::Fd::from(&dark),
                *dark_focus,
            ),
        )
        .await?;
    Ok(())
}
