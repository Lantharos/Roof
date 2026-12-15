use std::cell::{Cell, RefCell};
use std::rc::Rc;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::Context;
use libpulse_binding::def::{SinkState, SourceState};
use libpulse_binding::mainloop::standard::Mainloop;
use libpulse_binding::proplist::Proplist;
use libpulse_binding::volume::{ChannelVolumes, Volume};
use roof_status::pulse::wait;

const FORM_FACTOR: &str = "device.form_factor";
const BUILT_IN_PORTS: [&str; 4] = [
    "[OUT] Speaker",
    "[OUT] Handset",
    "analog-output-speaker",
    "analog-output",
];

pub(super) struct Device {
    output: bool,
    name: String,
    volume: ChannelVolumes,
    pub(super) muted: bool,
    pub(super) running: bool,
    pub(super) label: Option<String>,
}

impl Device {
    pub(super) fn current(
        mainloop: &mut Mainloop,
        context: &Context,
        output: bool,
    ) -> Option<Self> {
        let name = default_name(mainloop, context, output)?;
        let found = Rc::new(RefCell::new(None));
        let done = Rc::new(Cell::new(false));
        let (filled, finished) = (Rc::clone(&found), Rc::clone(&done));
        let introspect = context.introspect();
        if output {
            let operation = introspect.get_sink_info_by_name(&name, move |result| match result {
                ListResult::Item(sink) => {
                    let port = sink.active_port.as_ref();
                    *filled.borrow_mut() = Some(Self {
                        output,
                        name: sink.name.as_deref().unwrap_or_default().to_owned(),
                        volume: sink.volume,
                        muted: sink.mute,
                        running: sink.state == SinkState::Running,
                        label: label(
                            &sink.proplist,
                            port.and_then(|port| port.name.as_deref()),
                            port.and_then(|port| port.description.as_deref()),
                            sink.description.as_deref(),
                        ),
                    });
                }
                _ => finished.set(true),
            });
            wait(mainloop, &operation, &done);
        } else {
            let operation = introspect.get_source_info_by_name(&name, move |result| match result {
                ListResult::Item(source) => {
                    let port = source.active_port.as_ref();
                    *filled.borrow_mut() = Some(Self {
                        output,
                        name: source.name.as_deref().unwrap_or_default().to_owned(),
                        volume: source.volume,
                        muted: source.mute,
                        running: source.state == SourceState::Running,
                        label: label(
                            &source.proplist,
                            port.and_then(|port| port.name.as_deref()),
                            port.and_then(|port| port.description.as_deref()),
                            source.description.as_deref(),
                        ),
                    });
                }
                _ => finished.set(true),
            });
            wait(mainloop, &operation, &done);
        }
        found.take()
    }

    pub(super) fn level(&self) -> f64 {
        f64::from(self.volume.max().0) / f64::from(Volume::NORMAL.0)
    }

    pub(super) fn set_level(&self, mainloop: &mut Mainloop, context: &Context, level: f64) -> bool {
        let wanted = Volume((level * f64::from(Volume::NORMAL.0)).round() as u32);
        if wanted == self.volume.max() {
            return false;
        }
        let mut volume = self.volume;
        volume.scale(wanted);
        let mut introspect = context.introspect();
        let done = Rc::new(Cell::new(false));
        let finished = Rc::clone(&done);
        let callback = Some(Box::new(move |_| finished.set(true)) as Box<dyn FnMut(bool)>);
        let operation = if self.output {
            introspect.set_sink_volume_by_name(&self.name, &volume, callback)
        } else {
            introspect.set_source_volume_by_name(&self.name, &volume, callback)
        };
        wait(mainloop, &operation, &done);
        true
    }

    pub(super) fn mute(&self, mainloop: &mut Mainloop, context: &Context, muted: bool) {
        let mut introspect = context.introspect();
        let done = Rc::new(Cell::new(false));
        let finished = Rc::clone(&done);
        let callback = Some(Box::new(move |_| finished.set(true)) as Box<dyn FnMut(bool)>);
        let operation = if self.output {
            introspect.set_sink_mute_by_name(&self.name, muted, callback)
        } else {
            introspect.set_source_mute_by_name(&self.name, muted, callback)
        };
        wait(mainloop, &operation, &done);
    }
}

fn default_name(mainloop: &mut Mainloop, context: &Context, output: bool) -> Option<String> {
    let name = Rc::new(RefCell::new(None));
    let done = Rc::new(Cell::new(false));
    let (filled, finished) = (Rc::clone(&name), Rc::clone(&done));
    let operation = context.introspect().get_server_info(move |server| {
        let chosen = if output {
            &server.default_sink_name
        } else {
            &server.default_source_name
        };
        *filled.borrow_mut() = chosen.as_deref().map(str::to_owned);
        finished.set(true);
    });
    wait(mainloop, &operation, &done);
    name.take()
}

fn label(
    properties: &Proplist,
    port: Option<&str>,
    port_description: Option<&str>,
    description: Option<&str>,
) -> Option<String> {
    let internal = properties.get_str(FORM_FACTOR).as_deref() == Some("internal");
    if internal && port.is_none_or(|port| BUILT_IN_PORTS.contains(&port)) {
        return None;
    }
    port_description.or(description).map(str::to_owned)
}
