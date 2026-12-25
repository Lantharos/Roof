use std::env;
use std::fs::{self, File};
use std::io::Seek;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use image::codecs::jpeg::JpegEncoder;
use rustix::fs::{MemfdFlags, memfd_create};
use serde::Serialize;
use settings::{LockLook, Snapshot};
use wallpaper::Mode;
use zbus::Connection;
use zbus::DynamicType;

const DELAY: Duration = Duration::from_millis(1500);
const COPY_QUALITY: u8 = 95;
const SHUFFLE: &str = "/com/lantharos/luft/wallpaper-shuffle";
const LOCK_PICTURE: &str = "/com/lantharos/luft/lock-screen-picture";
const LOCK_PICTURE_SHOWN: &str = "/com/lantharos/luft/lock-screen-picture-shown";
const CENTER: (f64, f64) = (0.5, 0.5);
const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";
const DARK_SCHEDULE: &str = "/com/lantharos/luft/dark-schedule";
const DARK_FROM: &str = "/com/lantharos/luft/dark-schedule-from";
const DARK_TO: &str = "/com/lantharos/luft/dark-schedule-to";
const COORDINATES: &str = "/com/lantharos/luft/night-light/last-coordinates";
const UNKNOWN_PLACE: (f64, f64) = (91.0, 181.0);
const ROUNDED: &str = "/com/lantharos/luft/rounded-window-corners";

type Appearance = [(String, (f64, f64)); 2];

fn record(name: &str) -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&env::var_os("HOME").unwrap_or_default()).join(".local/state"))
        .join("roof")
        .join(name)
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

/// How the login screen dresses for this account besides its wallpaper.
#[derive(Clone, PartialEq, Debug)]
struct Style {
    scheme: &'static str,
    schedule: String,
    window: (f64, f64),
    coordinates: (f64, f64),
    rounded_corners: bool,
    lock: (String, String, String, String, String, String, f64),
}

impl Style {
    fn read(snapshot: &Snapshot) -> Self {
        let lock = LockLook::of(snapshot);
        Self {
            scheme: match snapshot.text(COLOR_SCHEME).as_deref() {
                Some("prefer-dark") => "dark",
                _ => "light",
            },
            schedule: snapshot.text(DARK_SCHEDULE).unwrap_or_else(|| "off".into()),
            window: (
                snapshot.number(DARK_FROM, 20.0),
                snapshot.number(DARK_TO, 7.0),
            ),
            coordinates: snapshot.numbers(COORDINATES).unwrap_or(UNKNOWN_PLACE),
            rounded_corners: snapshot.flag(ROUNDED, true),
            lock: (
                lock.clock,
                lock.clock_color,
                lock.date,
                lock.material,
                lock.clock_place,
                lock.sign_in_place,
                lock.clock_size,
            ),
        }
    }
}

#[derive(Clone, PartialEq)]
struct Wanted {
    appearance: Appearance,
    shuffling: String,
    style: Style,
}

struct Job {
    appearance: Option<Appearance>,
    style: Style,
}

pub(crate) struct Login {
    wanted: Option<Wanted>,
    shuffling: String,
    due: Option<Instant>,
    jobs: Sender<Job>,
}

impl Login {
    pub(crate) fn new() -> Self {
        let (jobs, queued) = channel::<Job>();
        thread::spawn(move || queued.iter().for_each(deliver));
        Self {
            wanted: None,
            shuffling: String::new(),
            due: None,
            jobs,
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
        let wanted = Some(Wanted {
            appearance,
            shuffling,
            style: Style::read(snapshot),
        });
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
        let Some(wanted) = self.wanted.clone() else {
            return;
        };
        let unchanged_shuffle = !wanted.shuffling.is_empty() && wanted.shuffling == self.shuffling;
        self.shuffling = wanted.shuffling;
        let _ = self.jobs.send(Job {
            appearance: (!unchanged_shuffle).then_some(wanted.appearance),
            style: wanted.style,
        });
    }
}

/// Runs away from the wallpaper, since the login screen answers only after it
/// has encoded the pictures.
fn deliver(job: Job) {
    let style = job.style;
    once("login-style", format!("{style:?}"), "style", || {
        zbus::block_on(call(
            "SetStyle",
            &(
                style.scheme,
                &style.schedule,
                style.window,
                style.coordinates,
                style.rounded_corners,
                &style.lock,
            ),
        ))
    });
    if let Some(appearance) = job.appearance
        && let Some(identity) = identity(&appearance)
    {
        once("login-wallpaper", identity, "wallpaper", || {
            zbus::block_on(send(&appearance))
        });
    }
}

/// Sends what differs from the last time and notes it once it arrived.
fn once(name: &str, identity: String, what: &str, send: impl FnOnce() -> zbus::Result<()>) {
    let record = record(name);
    if fs::read_to_string(&record).is_ok_and(|sent| sent == identity) {
        return;
    }
    if let Err(error) = send() {
        if !matches!(&error, zbus::Error::MethodError(name, ..) if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown")
        {
            eprintln!("wallpaper: the login screen {what} was not updated: {error}");
        }
        return;
    }
    if let Some(folder) = record.parent() {
        let _ = fs::create_dir_all(folder);
    }
    let _ = fs::write(record, identity);
}

async fn call(method: &str, body: &(impl Serialize + DynamicType)) -> zbus::Result<()> {
    Connection::system()
        .await?
        .call_method(
            Some("com.lantharos.Greeter1"),
            "/com/lantharos/Greeter1",
            Some("com.lantharos.Greeter1"),
            method,
            body,
        )
        .await?;
    Ok(())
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
    call(
        "SetAppearance",
        &(
            zbus::Fd::from(&light),
            *light_focus,
            zbus::Fd::from(&dark),
            *dark_focus,
        ),
    )
    .await
}
