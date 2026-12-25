use std::ffi::CString;
use std::sync::mpsc::{self, Sender};
use std::thread;

use crate::audio::Client;

pub(super) enum Sound {
    Volume {
        input: bool,
        name: String,
        percent: f64,
    },
    Mute {
        input: bool,
        name: String,
        muted: bool,
    },
    Default {
        input: bool,
        name: String,
    },
}

pub(super) fn start() -> Sender<Sound> {
    let (sender, received) = mpsc::channel::<Sound>();
    let spawned = thread::Builder::new()
        .name("roof-sound-control".into())
        .spawn(move || {
            let mut client = None;
            for sound in received {
                if !client.as_mut().is_some_and(Client::stands) {
                    client = Client::connect(c"Roof controls");
                }
                if let Some(server) = client.as_mut() {
                    apply(server, sound);
                }
            }
        });
    spawned.expect("threads start");
    sender
}

fn apply(client: &mut Client, sound: Sound) -> Option<()> {
    match sound {
        Sound::Volume {
            input,
            name,
            percent,
        } => {
            let name = CString::new(name).ok()?;
            client.set_percent(!input, &name, percent)
        }
        Sound::Mute { input, name, muted } => {
            let name = CString::new(name).ok()?;
            client.mute_named(!input, &name, muted)
        }
        Sound::Default { input, name } => {
            let name = CString::new(name).ok()?;
            client.set_default(!input, &name)
        }
    }
}
