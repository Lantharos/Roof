use std::cell::{Cell, RefCell};
use std::rc::Rc;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::Context;
use libpulse_binding::mainloop::standard::Mainloop;
use roof_status::pulse::{connect, wait};

struct Stream {
    index: u32,
    name: String,
}

pub(super) fn choose(card: u32, [output, input]: [Option<&str>; 2]) {
    let Some((mut mainloop, mut context)) = connect("Roof headset") else {
        eprintln!("roof-osd: the sound server isn't there to switch to the headset");
        return;
    };
    if let Some(port) = output {
        select(&mut mainloop, &mut context, card, port, true);
    }
    if let Some(port) = input {
        select(&mut mainloop, &mut context, card, port, false);
    }
}

fn select(mainloop: &mut Mainloop, context: &mut Context, card: u32, port: &str, output: bool) {
    let Some(stream) = with_port(mainloop, context, card, port, output) else {
        return;
    };
    let mut introspect = context.introspect();
    let done = Rc::new(Cell::new(false));
    let finished = Rc::clone(&done);
    let switched = move |_| finished.set(true);
    let operation = if output {
        introspect.set_sink_port_by_index(stream.index, port, Some(Box::new(switched)))
    } else {
        introspect.set_source_port_by_index(stream.index, port, Some(Box::new(switched)))
    };
    wait(mainloop, &operation, &done);
    let done = Rc::new(Cell::new(false));
    let finished = Rc::clone(&done);
    let switched = move |_| finished.set(true);
    let operation = if output {
        context.set_default_sink(&stream.name, switched)
    } else {
        context.set_default_source(&stream.name, switched)
    };
    wait(mainloop, &operation, &done);
}

fn with_port(
    mainloop: &mut Mainloop,
    context: &Context,
    card: u32,
    port: &str,
    output: bool,
) -> Option<Stream> {
    let found = Rc::new(RefCell::new(None));
    let done = Rc::new(Cell::new(false));
    let (filled, finished, port) = (Rc::clone(&found), Rc::clone(&done), port.to_owned());
    let seen = move |index: u32, name: Option<&str>, on: Option<u32>, has: bool| {
        if on == Some(card) && has {
            *filled.borrow_mut() = Some(Stream {
                index,
                name: name.unwrap_or_default().to_owned(),
            });
        }
    };
    let introspect = context.introspect();
    if output {
        let operation = introspect.get_sink_info_list(move |listed| match listed {
            ListResult::Item(sink) => seen(
                sink.index,
                sink.name.as_deref(),
                sink.card,
                sink.ports
                    .iter()
                    .any(|known| known.name.as_deref() == Some(port.as_str())),
            ),
            _ => finished.set(true),
        });
        wait(mainloop, &operation, &done);
    } else {
        let operation = introspect.get_source_info_list(move |listed| match listed {
            ListResult::Item(source) => seen(
                source.index,
                source.name.as_deref(),
                source.card,
                source
                    .ports
                    .iter()
                    .any(|known| known.name.as_deref() == Some(port.as_str())),
            ),
            _ => finished.set(true),
        });
        wait(mainloop, &operation, &done);
    }
    found.take()
}
