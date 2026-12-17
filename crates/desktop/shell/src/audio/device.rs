use std::ffi::{CStr, c_char, c_void};

use libpulse_binding::volume::{ChannelVolumes, Volume};
use libpulse_sys as pa;

const BUILT_IN_PORTS: [&str; 4] = [
    "[OUT] Speaker",
    "[OUT] Handset",
    "analog-output-speaker",
    "analog-output",
];

pub(crate) struct Device {
    pub(super) output: bool,
    pub(super) index: u32,
    pub(super) volume: ChannelVolumes,
    pub(super) card: u32,
    pub(super) ports: Vec<String>,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) muted: bool,
    pub(crate) running: bool,
    pub(crate) label: Option<String>,
    pub(crate) monitor: Option<String>,
}

impl Device {
    pub(crate) fn level(&self) -> f64 {
        f64::from(self.volume.max().0) / f64::from(Volume::NORMAL.0)
    }

    pub(crate) fn percent(&self) -> f64 {
        (100.0 * f64::from(self.volume.avg().0) / f64::from(Volume::NORMAL.0)).round()
    }

    pub(crate) fn playing(&self, sinks: &[u32]) -> bool {
        !self.muted && sinks.contains(&self.index)
    }
}

pub(super) unsafe fn text(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
}

macro_rules! device_callback {
    ($callback:ident, $info:ty, $output:literal, $monitor:ident) => {
        pub(super) extern "C" fn $callback(
            _: *mut pa::pa_context,
            info: *const $info,
            end: i32,
            data: *mut c_void,
        ) {
            if end != 0 || info.is_null() {
                return;
            }
            unsafe {
                let devices = &mut *data.cast::<Vec<Device>>();
                let state = (&raw const (*info).state).cast::<i32>().read();
                let description = text((*info).description);
                let port = (*info).active_port;
                let (port_name, port_label) = if port.is_null() {
                    (None, None)
                } else {
                    (text((*port).name), text((*port).description))
                };
                let properties = (*info).proplist;
                let internal = !properties.is_null()
                    && text(pa::pa_proplist_gets(
                        properties,
                        c"device.form_factor".as_ptr(),
                    ))
                    .as_deref()
                        == Some("internal");
                let label = if internal
                    && port_name
                        .as_deref()
                        .is_none_or(|p| BUILT_IN_PORTS.contains(&p))
                {
                    None
                } else {
                    port_label.or_else(|| description.clone())
                };
                let ports = (0..(*info).n_ports as usize)
                    .filter_map(|index| {
                        let port = *(*info).ports.add(index);
                        text((*port).name)
                    })
                    .collect();
                devices.push(Device {
                    output: $output,
                    index: (*info).index,
                    volume: (*info).volume.into(),
                    card: (*info).card,
                    ports,
                    name: text((*info).name).unwrap_or_default(),
                    description: description.unwrap_or_default(),
                    muted: (*info).mute != 0,
                    running: state == pa::PA_SINK_RUNNING as i32,
                    label,
                    monitor: text((*info).$monitor),
                });
            }
        }
    };
}

device_callback!(sink, pa::pa_sink_info, true, monitor_source_name);
device_callback!(source, pa::pa_source_info, false, monitor_of_sink_name);
