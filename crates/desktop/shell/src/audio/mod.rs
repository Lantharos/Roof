mod device;
mod watch;

use std::ffi::{CStr, CString, c_void};
use std::ptr::{null, null_mut};

use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::volume::Volume;
use libpulse_sys as pa;
use status::pulse;

pub(crate) use device::Device;
pub(crate) use watch::Snapshot;

pub(crate) struct Client {
    context: *mut pa::pa_context,
    mainloop: Mainloop,
}

impl Drop for Client {
    fn drop(&mut self) {
        unsafe {
            pa::pa_context_disconnect(self.context);
            pa::pa_context_unref(self.context);
        }
    }
}

impl Client {
    pub(crate) fn connect(name: &CStr) -> Option<Self> {
        let mainloop = Mainloop::new()?;
        let context = unsafe { pa::pa_context_new(mainloop.get_api().as_ref(), name.as_ptr()) };
        if context.is_null() {
            return None;
        }
        let mut client = Self { context, mainloop };
        if unsafe { pa::pa_context_connect(context, null(), pa::PA_CONTEXT_NOFLAGS, null()) } < 0 {
            return None;
        }
        while !client.ready() {
            client.step()?;
        }
        Some(client)
    }

    fn step(&mut self) -> Option<()> {
        if !matches!(self.mainloop.iterate(true), IterateResult::Success(_)) {
            return None;
        }
        pa::pa_context_is_good(unsafe { pa::pa_context_get_state(self.context) }).then_some(())
    }

    /// Whether the connection still stands after it was left alone.
    pub(crate) fn stands(&mut self) -> bool {
        pulse::catch_up(&mut self.mainloop);
        self.ready()
    }

    fn ready(&self) -> bool {
        unsafe { pa::pa_context_get_state(self.context) == pa::PA_CONTEXT_READY }
    }

    fn wait<const N: usize>(&mut self, operations: [*mut pa::pa_operation; N]) -> Option<()> {
        let mut success = true;
        for operation in operations {
            if operation.is_null() {
                success = false;
                continue;
            }
            unsafe {
                while success && pa::pa_operation_get_state(operation) == pa::PA_OPERATION_RUNNING {
                    success = self.step().is_some();
                }
                if pa::pa_operation_get_state(operation) != pa::PA_OPERATION_DONE {
                    pa::pa_operation_cancel(operation);
                    success = false;
                }
                pa::pa_operation_unref(operation);
            }
        }
        success.then_some(())
    }

    pub(crate) fn current(&mut self, output: bool) -> Option<Device> {
        self.named(
            output,
            if output {
                c"@DEFAULT_SINK@"
            } else {
                c"@DEFAULT_SOURCE@"
            },
        )
    }

    fn named(&mut self, output: bool, name: &CStr) -> Option<Device> {
        let mut devices = Vec::<Device>::new();
        let data = (&raw mut devices).cast::<c_void>();
        let context = self.context;
        let operation = unsafe {
            if output {
                pa::pa_context_get_sink_info_by_name(
                    context,
                    name.as_ptr(),
                    Some(device::sink),
                    data,
                )
            } else {
                pa::pa_context_get_source_info_by_name(
                    context,
                    name.as_ptr(),
                    Some(device::source),
                    data,
                )
            }
        };
        self.wait([operation])?;
        devices.pop()
    }

    pub(crate) fn mute(&mut self, device: &Device, muted: bool) {
        let operation = unsafe {
            let set = if device.output {
                pa::pa_context_set_sink_mute_by_index
            } else {
                pa::pa_context_set_source_mute_by_index
            };
            set(self.context, device.index, muted.into(), None, null_mut())
        };
        self.wait([operation]);
    }

    pub(crate) fn mute_named(&mut self, output: bool, name: &CStr, muted: bool) -> Option<()> {
        let set = if output {
            pa::pa_context_set_sink_mute_by_name
        } else {
            pa::pa_context_set_source_mute_by_name
        };
        self.wait([unsafe { set(self.context, name.as_ptr(), muted.into(), None, null_mut()) }])
    }

    pub(crate) fn set_default(&mut self, output: bool, name: &CStr) -> Option<()> {
        let set = if output {
            pa::pa_context_set_default_sink
        } else {
            pa::pa_context_set_default_source
        };
        self.wait([unsafe { set(self.context, name.as_ptr(), None, null_mut()) }])
    }

    pub(crate) fn set_percent(&mut self, output: bool, name: &CStr, percent: f64) -> Option<()> {
        let device = self.named(output, name)?;
        self.set_level(&device, percent / 100.0);
        Some(())
    }

    pub(crate) fn set_level(&mut self, device: &Device, level: f64) -> bool {
        let wanted = Volume((level * f64::from(Volume::NORMAL.0)).round() as u32);
        if wanted == device.volume.max() {
            return false;
        }
        let mut volume = device.volume;
        volume.scale(wanted);
        self.set_volume(device, &volume).is_some()
    }

    fn set_volume(
        &mut self,
        device: &Device,
        volume: &libpulse_binding::volume::ChannelVolumes,
    ) -> Option<()> {
        let operation = unsafe {
            let set = if device.output {
                pa::pa_context_set_sink_volume_by_index
            } else {
                pa::pa_context_set_source_volume_by_index
            };
            set(
                self.context,
                device.index,
                volume.as_ref(),
                None,
                null_mut(),
            )
        };
        self.wait([operation])
    }

    pub(crate) fn select(&mut self, card: u32, port: &str, output: bool) -> Option<()> {
        let mut devices = Vec::<Device>::new();
        let data = (&raw mut devices).cast::<c_void>();
        let operation = unsafe {
            if output {
                pa::pa_context_get_sink_info_list(self.context, Some(device::sink), data)
            } else {
                pa::pa_context_get_source_info_list(self.context, Some(device::source), data)
            }
        };
        self.wait([operation])?;
        let device = devices
            .iter()
            .find(|d| d.card == card && d.ports.iter().any(|p| p == port))?;
        let port = CString::new(port).ok()?;
        let name = CString::new(device.name.as_str()).ok()?;
        let switch_port = if output {
            pa::pa_context_set_sink_port_by_index
        } else {
            pa::pa_context_set_source_port_by_index
        };
        unsafe {
            self.wait([switch_port(
                self.context,
                device.index,
                port.as_ptr(),
                None,
                null_mut(),
            )])?;
        }
        self.set_default(output, &name)
    }
}
