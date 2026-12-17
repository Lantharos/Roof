use std::ffi::c_void;
use std::ptr::null_mut;

use libpulse_sys as pa;

use super::{Client, Device, device};

#[derive(Default)]
pub(crate) struct Snapshot {
    pub(crate) output: String,
    pub(crate) input: String,
    pub(crate) outputs: Vec<Device>,
    pub(crate) inputs: Vec<Device>,
    pub(crate) playing: Vec<u32>,
}

extern "C" fn defaults(
    _: *mut pa::pa_context,
    server: *const pa::pa_server_info,
    data: *mut c_void,
) {
    if server.is_null() {
        return;
    }
    unsafe {
        let target = data.cast::<Snapshot>();
        (*target).output = device::text((*server).default_sink_name).unwrap_or_default();
        (*target).input = device::text((*server).default_source_name).unwrap_or_default();
    }
}

extern "C" fn playing(
    _: *mut pa::pa_context,
    input: *const pa::pa_sink_input_info,
    end: i32,
    data: *mut c_void,
) {
    if end != 0 || input.is_null() {
        return;
    }
    unsafe {
        if (*input).corked == 0 && (*input).mute == 0 {
            (*data.cast::<Vec<u32>>()).push((*input).sink);
        }
    }
}

extern "C" fn changed(_: *mut pa::pa_context, _: u32, _: u32, data: *mut c_void) {
    unsafe { *data.cast::<bool>() = true };
}

impl Client {
    fn snapshot(&mut self) -> Option<Snapshot> {
        let mut snapshot = Snapshot::default();
        let c = self.context;
        let operations = unsafe {
            [
                pa::pa_context_get_server_info(c, Some(defaults), (&raw mut snapshot).cast()),
                pa::pa_context_get_sink_info_list(
                    c,
                    Some(device::sink),
                    (&raw mut snapshot.outputs).cast(),
                ),
                pa::pa_context_get_source_info_list(
                    c,
                    Some(device::source),
                    (&raw mut snapshot.inputs).cast(),
                ),
                pa::pa_context_get_sink_input_info_list(
                    c,
                    Some(playing),
                    (&raw mut snapshot.playing).cast(),
                ),
            ]
        };
        self.wait(operations)?;
        Some(snapshot)
    }

    pub(crate) fn follow(mut self, publish: impl Fn(Snapshot)) {
        let mut dirty = true;
        let mask = pa::PA_SUBSCRIPTION_MASK_SINK
            | pa::PA_SUBSCRIPTION_MASK_SOURCE
            | pa::PA_SUBSCRIPTION_MASK_SINK_INPUT
            | pa::PA_SUBSCRIPTION_MASK_SERVER;
        let operation = unsafe {
            pa::pa_context_set_subscribe_callback(
                self.context,
                Some(changed),
                (&raw mut dirty).cast(),
            );
            pa::pa_context_subscribe(self.context, mask, None, null_mut())
        };
        if self.wait([operation]).is_some() {
            loop {
                if dirty {
                    dirty = false;
                    let Some(snapshot) = self.snapshot() else {
                        break;
                    };
                    publish(snapshot);
                } else if self.step().is_none() {
                    break;
                }
            }
        }
        unsafe { pa::pa_context_set_subscribe_callback(self.context, None, null_mut()) };
    }
}
