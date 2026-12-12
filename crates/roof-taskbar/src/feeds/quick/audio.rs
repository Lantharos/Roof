use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::{self, Sender};
use std::thread;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::operation;
use libpulse_binding::volume::{ChannelVolumes, Volume};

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
            let Some((mut mainloop, mut context)) = connect() else {
                eprintln!("roof-taskbar: the sound server refused control");
                return;
            };
            for sound in received {
                apply(&mut mainloop, &mut context, sound);
            }
        });
    spawned.expect("threads start");
    sender
}

fn connect() -> Option<(Mainloop, Context)> {
    let mut mainloop = Mainloop::new()?;
    let mut context = Context::new(&mainloop, "Roof controls")?;
    context.connect(None, FlagSet::NOFLAGS, None).ok()?;
    loop {
        if !matches!(mainloop.iterate(true), IterateResult::Success(_)) {
            return None;
        }
        match context.get_state() {
            State::Ready => return Some((mainloop, context)),
            State::Failed | State::Terminated => return None,
            _ => {}
        }
    }
}

fn wait<T: ?Sized>(
    mainloop: &mut Mainloop,
    operation: &operation::Operation<T>,
    done: &Cell<bool>,
) {
    while !done.get() && operation.get_state() == operation::State::Running {
        if !matches!(mainloop.iterate(true), IterateResult::Success(_)) {
            return;
        }
    }
}

fn channels(mainloop: &mut Mainloop, context: &Context, input: bool, name: &str) -> u8 {
    let introspect = context.introspect();
    let count = Rc::new(Cell::new(0));
    let done = Rc::new(Cell::new(false));
    let (found, finished) = (Rc::clone(&count), Rc::clone(&done));
    if input {
        let operation = introspect.get_source_info_by_name(name, move |result| match result {
            ListResult::Item(source) => found.set(source.volume.len()),
            _ => finished.set(true),
        });
        wait(mainloop, &operation, &done);
    } else {
        let operation = introspect.get_sink_info_by_name(name, move |result| match result {
            ListResult::Item(sink) => found.set(sink.volume.len()),
            _ => finished.set(true),
        });
        wait(mainloop, &operation, &done);
    }
    count.get()
}

fn apply(mainloop: &mut Mainloop, context: &mut Context, sound: Sound) {
    let channel_count = match &sound {
        Sound::Volume { input, name, .. } => channels(mainloop, context, *input, name),
        _ => 0,
    };
    let mut introspect = context.introspect();
    let done = Rc::new(Cell::new(false));
    let finished = Rc::clone(&done);
    let callback = move |_| finished.set(true);
    let operation = match sound {
        Sound::Volume {
            input,
            name,
            percent,
        } => {
            let mut volumes = ChannelVolumes::default();
            volumes.set(
                channel_count.max(1),
                Volume((percent / 100.0 * f64::from(Volume::NORMAL.0)) as u32),
            );
            if input {
                introspect.set_source_volume_by_name(&name, &volumes, Some(Box::new(callback)))
            } else {
                introspect.set_sink_volume_by_name(&name, &volumes, Some(Box::new(callback)))
            }
        }
        Sound::Mute { input, name, muted } => {
            if input {
                introspect.set_source_mute_by_name(&name, muted, Some(Box::new(callback)))
            } else {
                introspect.set_sink_mute_by_name(&name, muted, Some(Box::new(callback)))
            }
        }
        Sound::Default { input, name } => {
            if input {
                context.set_default_source(&name, callback)
            } else {
                context.set_default_sink(&name, callback)
            }
        }
    };
    wait(mainloop, &operation, &done);
}
