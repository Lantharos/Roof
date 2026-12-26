mod chime;
mod headset;
mod playback;
mod plugged;
mod sample;
mod service;
mod theme;

use std::sync::mpsc::{self, Sender};
use std::thread;

use libpulse_binding::context::{Context, State};
use libpulse_binding::mainloop::standard::Mainloop;
use libpulse_binding::volume::Volume as Level;
use settings::Snapshot;
use status::pulse;

use crate::audio::Client;
use crate::osd::notice::{Notice, Osd};
pub(crate) use chime::Chime;
use chime::Chimes;
pub(crate) use playback::Origin;
use playback::Playbacks;
pub(crate) use plugged::Plugged;
pub(super) use service::serve;

const STEP: f64 = 0.06;
const PRECISE_STEP: f64 = 0.02;
const ABOVE_FULL: &str = "/org/gnome/desktop/sound/allow-volume-above-100-percent";
const OUTPUT_ICONS: [&str; 5] = [
    "audio-volume-muted",
    "audio-volume-low",
    "audio-volume-medium",
    "audio-volume-high",
    "audio-volume-overamplified",
];
const INPUT_ICONS: [&str; 4] = [
    "microphone-sensitivity-muted",
    "microphone-sensitivity-low",
    "microphone-sensitivity-medium",
    "microphone-sensitivity-high",
];

#[derive(Clone, Copy)]
pub(crate) enum Change {
    Mute,
    Down,
    Up,
}

pub(crate) enum Sound {
    Volume(Volume),
    Chime(Chime),
    UnlessOriginPlays(Chime, Origin),
}

pub(crate) struct Volume {
    pub(crate) output: bool,
    pub(crate) change: Change,
    pub(crate) quiet: bool,
    pub(crate) precise: bool,
}

struct Server {
    mainloop: Mainloop,
    context: Context,
    chimes: Chimes,
}

pub(crate) fn start(osd: Osd) -> Result<Sender<Sound>, adler::Error> {
    let (sender, received) = mpsc::channel::<Sound>();
    headset::follow();
    let chimes = start_chimes(osd.clone())?;
    thread::Builder::new()
        .name("osd-sound".into())
        .spawn(move || {
            let mut volume = None;
            for sound in received {
                let chime = match sound {
                    Sound::Volume(asked) => {
                        if !volume.as_mut().is_some_and(Client::stands) {
                            volume = Client::connect(c"Roof volume");
                        }
                        let Some(client) = volume.as_mut() else {
                            continue;
                        };
                        if !change(client, &osd, asked) {
                            continue;
                        }
                        (Chime::Volume, None)
                    }
                    Sound::Chime(chime) => (chime, None),
                    Sound::UnlessOriginPlays(chime, origin) => (chime, Some(origin)),
                };
                let _ = chimes.send(chime);
            }
        })?;
    Ok(sender)
}

/// Sounds are played on a thread of their own, where waiting for an app's sound or decoding one
/// holds up no volume key.
fn start_chimes(osd: Osd) -> Result<Sender<(Chime, Option<Origin>)>, adler::Error> {
    let (sender, received) = mpsc::channel::<(Chime, Option<Origin>)>();
    let playbacks = Playbacks::follow();
    thread::Builder::new()
        .name("osd-chime".into())
        .spawn(move || {
            let mut server = None;
            for (chime, origin) in received {
                if origin.is_some_and(|origin| playbacks.origin_plays(&origin)) {
                    continue;
                }
                if osd.locked() && !chime.heard_locked() {
                    continue;
                }
                let connected = server
                    .take()
                    .and_then(|mut server: Server| server.stands().then_some(server))
                    .or_else(|| {
                        let (mainloop, context) = pulse::connect("Roof sounds")?;
                        Some(Server {
                            mainloop,
                            context,
                            chimes: Chimes::default(),
                        })
                    });
                let Some(mut connected) = connected else {
                    eprintln!("shell: the sound server refused Roof's sounds");
                    continue;
                };
                connected.chime(chime);
                server = Some(connected);
            }
        })?;
    Ok(sender)
}

impl Server {
    fn stands(&mut self) -> bool {
        pulse::catch_up(&mut self.mainloop);
        self.context.get_state() == State::Ready
    }

    fn chime(&mut self, chime: Chime) {
        let settings = Snapshot::current();
        self.chimes
            .play(&mut self.mainloop, &mut self.context, &settings, chime);
    }
}

fn change(client: &mut Client, osd: &Osd, asked: Volume) -> bool {
    let Some(device) = client.current(asked.output) else {
        return false;
    };
    let settings = Snapshot::current();
    let max = if asked.output && settings.flag(ABOVE_FULL, false) {
        f64::from(Level::ui_max().0) / f64::from(Level::NORMAL.0)
    } else {
        1.0
    };
    let step = if asked.precise { PRECISE_STEP } else { STEP };
    let old = device.level();
    let (level, muted) = match asked.change {
        Change::Mute => (old, !device.muted),
        Change::Down if old <= step => (0.0, true),
        Change::Down => (old - step, device.muted),
        Change::Up if !device.muted || old == 0.0 => ((old + step).min(max), false),
        Change::Up => (old, false),
    };
    if muted != device.muted {
        client.mute(&device, muted);
    }
    let level_changed = client.set_level(&device, level);
    let shown = if muted { 0.0 } else { level.min(max) };
    osd.show(Notice {
        label: device.label.clone(),
        ..Notice::level(icon(asked.output, muted, shown), shown, max)
    });
    let changed = muted != device.muted || level_changed;
    asked.output && changed && !asked.quiet && !muted && !device.running
}

fn icon(output: bool, muted: bool, level: f64) -> &'static str {
    let names: &[&'static str] = if output { &OUTPUT_ICONS } else { &INPUT_ICONS };
    let index = if muted {
        0
    } else {
        ((3.0 * level).ceil() as usize).clamp(1, names.len() - 1)
    };
    names[index]
}
