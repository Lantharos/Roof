use std::ffi::{CStr, c_int, c_uint, c_void};
use std::sync::OnceLock;

use gstreamer as gst;
use gstreamer::glib;
use gstreamer::glib::translate::{FromGlib, FromGlibPtrFull, ToGlibPtrMut, UnsafeFrom};
use gstreamer::prelude::*;

const LIBRARY: &CStr = c"libgstcuda-1.0.so.0";
const CONTEXT: &str = "gst.cuda.context";
const SCHEDULE_BLOCKING_SYNC: c_uint = 0x4;

struct Context(gst::Context);

unsafe impl Send for Context {}
unsafe impl Sync for Context {}

fn symbol<T>(library: *mut c_void, name: &CStr) -> Option<T> {
    let found = unsafe { libc::dlsym(library, name.as_ptr()) };
    (!found.is_null()).then(|| unsafe { std::mem::transmute_copy(&found) })
}

fn sleeping_context() -> Option<gst::Context> {
    let library = unsafe { libc::dlopen(LIBRARY.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) };
    if library.is_null() {
        return None;
    }
    let load: extern "C" fn() -> glib::ffi::gboolean = symbol(library, c"gst_cuda_load_library")?;
    let init: extern "C" fn(c_uint) -> c_int = symbol(library, c"CuInit")?;
    let device_get: extern "C" fn(*mut c_int, c_int) -> c_int = symbol(library, c"CuDeviceGet")?;
    let create: extern "C" fn(*mut *mut c_void, c_uint, c_int) -> c_int =
        symbol(library, c"CuCtxCreate")?;
    let pop: extern "C" fn(*mut *mut c_void) -> c_int = symbol(library, c"CuCtxPopCurrent")?;
    let context_type: extern "C" fn() -> glib::ffi::GType =
        symbol(library, c"gst_cuda_context_get_type")?;
    let wrap: extern "C" fn(*mut c_void, c_int) -> *mut gst::ffi::GstObject =
        symbol(library, c"gst_cuda_context_new_wrapped")?;
    let (mut device, mut handle) = (0, std::ptr::null_mut());
    if load() == 0
        || init(0) != 0
        || device_get(&mut device, 0) != 0
        || create(&mut handle, SCHEDULE_BLOCKING_SYNC, device) != 0
    {
        return None;
    }
    pop(std::ptr::null_mut());
    let shared = unsafe { gst::Object::from_glib_full(wrap(handle, device)) };
    let mut value = glib::Value::from_type(unsafe { glib::Type::from_glib(context_type()) });
    unsafe {
        glib::gobject_ffi::g_value_set_object(value.to_glib_none_mut().0, shared.as_ptr().cast());
    }
    let mut context = gst::Context::new(CONTEXT, true);
    let structure = context
        .get_mut()
        .expect("new contexts are writable")
        .structure_mut();
    structure.set_value(CONTEXT, unsafe {
        glib::SendValue::unsafe_from(value.into_raw())
    });
    structure.set("cuda-device-id", 0u32);
    Some(context)
}

pub(crate) fn answer(request: &gst::message::NeedContext) {
    static SHARED: OnceLock<Option<Context>> = OnceLock::new();
    if request.context_type() != CONTEXT {
        return;
    }
    let shared = SHARED.get_or_init(|| sleeping_context().map(Context));
    if let (Some(Context(context)), Some(element)) = (shared, request.src())
        && let Some(element) = element.downcast_ref::<gst::Element>()
    {
        element.set_context(context);
    }
}
