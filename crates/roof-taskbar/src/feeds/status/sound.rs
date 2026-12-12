use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::introspect::Introspector;
use libpulse_binding::context::subscribe::InterestMaskSet;
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::volume::Volume;
use serde_json::json;

use super::Notifier;

pub(crate) fn watch(notifier: Notifier) {
    thread::Builder::new()
        .name("roof-sound".into())
        .spawn(move || {
            if let Err(error) = run(notifier) {
                eprintln!("roof-taskbar: no sound status: {error}");
            }
        })
        .expect("threads start");
}

fn run(notifier: Notifier) -> Result<(), adler::Error> {
    let mut mainloop = Mainloop::new().ok_or("PulseAudio's main loop failed to start")?;
    let context = Rc::new(RefCell::new(
        Context::new(&mainloop, "Roof").ok_or("PulseAudio refused a context")?,
    ));
    context.borrow_mut().connect(None, FlagSet::NOFLAGS, None)?;
    loop {
        iterate(&mut mainloop)?;
        match context.borrow().get_state() {
            State::Ready => break,
            State::Failed | State::Terminated => return Err("the sound server is gone".into()),
            _ => {}
        }
    }
    let introspect = Rc::new(context.borrow().introspect());
    let refresh = move || publish_default_sink(&introspect, notifier.clone());
    refresh();
    context
        .borrow_mut()
        .set_subscribe_callback(Some(Box::new(move |_, _, _| refresh())));
    context
        .borrow_mut()
        .subscribe(InterestMaskSet::SINK | InterestMaskSet::SERVER, |_| {});
    loop {
        iterate(&mut mainloop)?;
    }
}

fn iterate(mainloop: &mut Mainloop) -> Result<(), adler::Error> {
    match mainloop.iterate(true) {
        IterateResult::Success(_) => Ok(()),
        IterateResult::Quit(_) | IterateResult::Err(_) => Err("the sound server is gone".into()),
    }
}

fn publish_default_sink(introspect: &Rc<Introspector>, notifier: Notifier) {
    let sinks = Rc::clone(introspect);
    introspect.get_server_info(move |server| {
        let Some(name) = server.default_sink_name.as_deref() else {
            notifier.publish("sound", json!({ "present": false }).to_string());
            return;
        };
        let notifier = notifier.clone();
        sinks.get_sink_info_by_name(name, move |result| {
            if let ListResult::Item(sink) = result {
                let level = f64::from(sink.volume.avg().0) / f64::from(Volume::NORMAL.0);
                let json = json!({
                    "present": true,
                    "muted": sink.mute,
                    "percent": (level * 100.0).round(),
                });
                notifier.publish("sound", json.to_string());
            }
        });
    });
}
