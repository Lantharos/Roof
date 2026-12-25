mod markup;
mod notify;
mod recording;
mod saving;
mod shots;

use std::env;
use std::fs;
use std::io;
use std::os::fd::BorrowedFd;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use feeds::outbox::{self, Inbox, Outbox};
use i18n::t;
use image::{RgbaImage, imageops};
use serde::Deserialize;
use serde_json::json;
use status::policy::Policy;
use tiny_skia::Transform;

use crate::L10N;
use crate::osd::{Notice, Osd, Sound};
use markup::Drawn;
use notify::Notifications;
use shots::Target;

const REFUSED_ICON: &str = "camera-disabled-symbolic";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", tag = "do")]
enum Asked {
    Open {
        serial: u64,
        outputs: Vec<String>,
        windows: Vec<String>,
    },
    Take {
        #[serde(default)]
        quiet: bool,
        serial: u64,
        picture: PathBuf,
        pointer: Option<Pointer>,
        area: Option<Area>,
        #[serde(default)]
        strokes: Vec<Drawn>,
    },
    Close {
        serial: u64,
    },
    Snap {
        #[serde(default)]
        quiet: bool,
        window: Option<String>,
    },
    Record {
        output: String,
        rect: [f64; 4],
        pointer: bool,
    },
    Stop,
}

#[derive(Deserialize)]
struct Area {
    rect: [f64; 4],
    width: f64,
}

#[derive(Deserialize)]
struct Pointer {
    picture: PathBuf,
    x: i64,
    y: i64,
}

pub(crate) struct Capture {
    inbox: Inbox,
    asked: Sender<Asked>,
    recording: async_channel::Sender<recording::Asked>,
    osd: Osd,
}

impl Capture {
    pub(crate) fn start(osd: Osd, sound: Sender<Sound>) -> Result<Self, adler::Error> {
        let (outbox, inbox) = outbox::channel()?;
        let (asked, waiting) = mpsc::channel();
        let (recording, recordings) = async_channel::unbounded();
        thread::Builder::new().name("shell-capture".into()).spawn({
            let osd = osd.clone();
            move || work(&waiting, recordings, &outbox, &osd, sound)
        })?;
        Ok(Self {
            inbox,
            asked,
            recording,
            osd,
        })
    }
}

impl Feed for Capture {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "screenshot" {
            return false;
        }
        match serde_json::from_str(json) {
            Ok(Asked::Record { .. }) if !Policy::read().recording() => {
                self.osd.show(Notice::labelled(
                    REFUSED_ICON,
                    t!(L10N, "screenshot-record-managed"),
                ));
            }
            Ok(Asked::Record {
                output,
                rect,
                pointer,
            }) => {
                let rect = rect.map(|value| value.round() as i32);
                let wanted = recording::Wanted {
                    output,
                    rect,
                    pointer,
                };
                let _ = self.recording.try_send(recording::Asked::Record(wanted));
            }
            Ok(Asked::Stop) => {
                let _ = self.recording.try_send(recording::Asked::Stop);
            }
            Ok(asked) => {
                let _ = self.asked.send(asked);
            }
            Err(_) => {}
        }
        false
    }
}

fn shots_folder() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("roof-shots")
}

fn session_folder(serial: u64) -> PathBuf {
    shots_folder().join(serial.to_string())
}

fn work(
    waiting: &Receiver<Asked>,
    recordings: async_channel::Receiver<recording::Asked>,
    outbox: &Outbox,
    osd: &Osd,
    sound: Sender<Sound>,
) {
    let notifications = zbus::block_on(Notifications::follow())
        .inspect_err(|error| eprintln!("shell: screenshots won't be announced: {error}"))
        .ok();
    let recorder = (outbox.clone(), notifications.clone());
    let started = thread::Builder::new()
        .name("shell-recording".into())
        .spawn(move || {
            let (outbox, notifications) = recorder;
            let served = recording::serve(&recordings, &outbox, &sound, notifications.as_ref());
            if let Err(error) = served {
                eprintln!("shell: the screen can't be recorded: {error}");
            }
        });
    if let Err(error) = started {
        eprintln!("shell: the screen can't be recorded: {error}");
    }
    let _ = fs::remove_dir_all(shots_folder());
    for asked in waiting {
        match asked {
            Asked::Open {
                serial,
                outputs,
                windows,
            } => {
                if !Policy::read().screenshots() {
                    osd.show(Notice::labelled(
                        REFUSED_ICON,
                        t!(L10N, "screenshot-managed"),
                    ));
                    outbox.send("screenshot-refused", json!(serial).to_string());
                    continue;
                }
                open(serial, outputs, windows, outbox.clone());
            }
            Asked::Take {
                quiet,
                serial,
                picture,
                pointer,
                area,
                strokes,
            } => {
                let folder = session_folder(serial);
                let pictures = [Some(&picture), pointer.as_ref().map(|found| &found.picture)];
                if pictures
                    .iter()
                    .flatten()
                    .all(|path| path.starts_with(&folder))
                {
                    take(
                        &picture,
                        pointer,
                        area,
                        &strokes,
                        outbox,
                        notifications.as_ref().filter(|_| !quiet),
                    );
                }
            }
            Asked::Record { .. } | Asked::Stop => {}
            Asked::Close { serial } => {
                let _ = fs::remove_dir_all(session_folder(serial));
            }
            Asked::Snap { window, quiet } => {
                if !Policy::read().screenshots() {
                    osd.show(Notice::labelled(
                        REFUSED_ICON,
                        t!(L10N, "screenshot-managed"),
                    ));
                    continue;
                }
                let picture = shots_folder().join("snap.png");
                let _ = fs::create_dir_all(shots_folder());
                if shots::single(window.as_deref().map(Target::Window), &picture) {
                    take(
                        &picture,
                        None,
                        None,
                        &[],
                        outbox,
                        notifications.as_ref().filter(|_| !quiet),
                    );
                }
                let _ = fs::remove_file(picture);
            }
        }
    }
}

fn open(serial: u64, outputs: Vec<String>, windows: Vec<String>, outbox: Outbox) {
    let folder = session_folder(serial);
    let windows_outbox = outbox.clone();
    let windows_folder = folder.join("windows");
    thread::spawn(move || {
        let targets: Vec<Target<'_>> = outputs.iter().map(|name| Target::Output(name)).collect();
        let pictures = shots::pictures(&targets, &folder.join("outputs"));
        outbox.send(
            "screenshot-outputs",
            json!({ "serial": serial, "pictures": pictures }).to_string(),
        );
    });
    thread::spawn(move || {
        let targets: Vec<Target<'_>> = windows.iter().map(|id| Target::Window(id)).collect();
        let pictures = shots::pictures(&targets, &windows_folder);
        windows_outbox.send(
            "screenshot-windows",
            json!({ "serial": serial, "pictures": pictures }).to_string(),
        );
    });
}

fn finish(
    picture: &Path,
    pointer: Option<Pointer>,
    area: Option<Area>,
    strokes: &[Drawn],
) -> io::Result<RgbaImage> {
    let mut picture = saving::open(picture)?;
    if let Some(pointer) = pointer {
        let above = saving::open(&pointer.picture)?;
        imageops::overlay(&mut picture, &above, pointer.x, pointer.y);
    }
    let Some(Area { rect, width }) = area else {
        return Ok(picture);
    };
    let scale = f64::from(picture.width()) / width;
    let [x, y, width, height] = rect.map(|value| (value * scale).round().max(0.0) as u32);
    let picture = saving::cropped(&picture, [x, y, width, height]);
    if strokes.is_empty() {
        return Ok(picture);
    }
    let transform =
        Transform::from_scale(scale as f32, scale as f32).post_translate(-(x as f32), -(y as f32));
    Ok(markup::draw_on(picture, strokes, transform))
}

fn take(
    picture: &Path,
    pointer: Option<Pointer>,
    area: Option<Area>,
    strokes: &[Drawn],
    outbox: &Outbox,
    notifications: Option<&Notifications>,
) {
    let finished = if pointer.is_none() && area.is_none() {
        saving::keep(picture, &shots_folder())
    } else {
        finish(picture, pointer, area, strokes)
            .and_then(|picture| saving::save(&picture, &shots_folder()))
    };
    let saved = match finished {
        Ok(saved) => saved,
        Err(error) => {
            eprintln!("shell: the screenshot can't be saved: {error}");
            return;
        }
    };
    outbox.send(
        "screenshot-taken",
        json!({ "clip": saved.clip }).to_string(),
    );
    if let Some(notifications) = notifications {
        let announced = zbus::block_on(notifications.captured(saved.file.as_deref(), &saved.clip));
        if let Err(error) = announced {
            eprintln!("shell: the screenshot isn't announced: {error}");
        }
    }
}
