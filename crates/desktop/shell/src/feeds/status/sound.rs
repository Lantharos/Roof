use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::introspect::Introspector;
use libpulse_binding::context::subscribe::InterestMaskSet;
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::volume::Volume;
use serde_json::{Value, json};

use super::Notifier;

pub(crate) fn watch(notifier: Notifier) {
    thread::Builder::new()
        .name("roof-sound".into())
        .spawn(move || {
            if let Err(error) = run(notifier) {
                eprintln!("shell: no sound status: {error}");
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
    let refresh = move || {
        publish_default_sink(&introspect, notifier.clone());
        publish_devices(&introspect, notifier.clone());
    };
    refresh();
    context
        .borrow_mut()
        .set_subscribe_callback(Some(Box::new(move |_, _, _| refresh())));
    context.borrow_mut().subscribe(
        InterestMaskSet::SINK_INPUT
            | InterestMaskSet::SINK
            | InterestMaskSet::SOURCE
            | InterestMaskSet::SERVER,
        |_| {},
    );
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

#[derive(Default)]
struct Devices {
    default_output: String,
    default_input: String,
    outputs: Option<Vec<Value>>,
    inputs: Option<Vec<Value>>,
    monitor: Option<String>,
    sink: Option<u32>,
    playing: Option<Vec<u32>>,
}

fn device(name: Option<&str>, description: Option<&str>, volume: Volume, muted: bool) -> Value {
    let level = f64::from(volume.0) / f64::from(Volume::NORMAL.0);
    json!({
        "name": name.unwrap_or_default(),
        "description": description.unwrap_or_default(),
        "percent": (level * 100.0).round(),
        "muted": muted,
    })
}

fn publish_devices(introspect: &Rc<Introspector>, notifier: Notifier) {
    let lists = Rc::clone(introspect);
    introspect.get_server_info(move |server| {
        let devices = Rc::new(RefCell::new(Devices {
            default_output: server
                .default_sink_name
                .as_deref()
                .unwrap_or_default()
                .to_owned(),
            default_input: server
                .default_source_name
                .as_deref()
                .unwrap_or_default()
                .to_owned(),
            ..Devices::default()
        }));
        let outputs = Rc::clone(&devices);
        let sinks_done = notifier.clone();
        let mut collected = Vec::new();
        lists.get_sink_info_list(move |result| match result {
            ListResult::Item(sink) => {
                let mut devices = outputs.borrow_mut();
                if sink.name.as_deref() == Some(devices.default_output.as_str()) && !sink.mute {
                    devices.sink = Some(sink.index);
                    devices.monitor = sink.monitor_source_name.as_deref().map(str::to_owned);
                }
                collected.push(device(
                    sink.name.as_deref(),
                    sink.description.as_deref(),
                    sink.volume.avg(),
                    sink.mute,
                ));
            }
            _ => {
                outputs.borrow_mut().outputs = Some(std::mem::take(&mut collected));
                finish(&outputs, &sinks_done);
            }
        });
        let streams = Rc::clone(&devices);
        let streams_done = notifier.clone();
        let mut playing = Vec::new();
        lists.get_sink_input_info_list(move |result| match result {
            ListResult::Item(stream) => {
                if !stream.corked && !stream.mute {
                    playing.push(stream.sink);
                }
            }
            _ => {
                streams.borrow_mut().playing = Some(std::mem::take(&mut playing));
                finish(&streams, &streams_done);
            }
        });
        let inputs = Rc::clone(&devices);
        let sources_done = notifier.clone();
        let mut collected = Vec::new();
        lists.get_source_info_list(move |result| match result {
            ListResult::Item(source) if source.monitor_of_sink.is_none() => collected.push(device(
                source.name.as_deref(),
                source.description.as_deref(),
                source.volume.avg(),
                source.mute,
            )),
            ListResult::Item(_) => {}
            _ => {
                inputs.borrow_mut().inputs = Some(std::mem::take(&mut collected));
                finish(&inputs, &sources_done);
            }
        });
    });
}

fn finish(devices: &Rc<RefCell<Devices>>, notifier: &Notifier) {
    let devices = devices.borrow();
    let (Some(outputs), Some(inputs), Some(playing)) =
        (&devices.outputs, &devices.inputs, &devices.playing)
    else {
        return;
    };
    let json = json!({
        "monitor": devices.monitor.as_ref().filter(|_|devices.sink.is_some_and(|id|playing.contains(&id))),
        "output": devices.default_output,
        "input": devices.default_input,
        "outputs": outputs,
        "inputs": inputs,
    });
    notifier.publish("audio", json.to_string());
}
