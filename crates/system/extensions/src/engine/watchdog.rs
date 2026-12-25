use std::ffi::c_void;
use std::ptr;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::Error;

/// Ends a call into JavaScript that takes too long. A thread looks at the running call once in
/// that time at most, and not at all while nothing runs.
pub(super) struct Watchdog {
    context: v8::Global<v8::Context>,
    limit: Duration,
    began: Instant,
    stopped: Option<Option<String>>,
    looks: Sender<Duration>,
}

impl Watchdog {
    pub(super) fn start(
        isolate: &mut v8::Isolate,
        context: v8::Global<v8::Context>,
        limit: Duration,
    ) -> Result<(), Error> {
        let handle = isolate.thread_safe_handle();
        let (looks, waits) = mpsc::channel();
        looks.send(limit)?;
        isolate.set_slot(Self {
            context,
            limit,
            began: Instant::now(),
            stopped: None,
            looks,
        });
        thread::Builder::new()
            .name("roof-extensions-watchdog".into())
            .spawn(move || {
                for wait in waits {
                    thread::sleep(wait);
                    handle.request_interrupt(look, ptr::null_mut());
                }
            })?;
        Ok(())
    }

    pub(super) fn began(isolate: &mut v8::Isolate) {
        if let Some(watchdog) = isolate.get_slot_mut::<Self>() {
            watchdog.began = Instant::now();
        }
    }

    /// Lets JavaScript run again after a call was ended, and returns whose code that was.
    pub(super) fn stopped(isolate: &mut v8::Isolate) -> Option<Option<String>> {
        let stopped = isolate.get_slot_mut::<Self>()?.stopped.take()?;
        isolate.cancel_terminate_execution();
        Some(stopped)
    }
}

unsafe extern "C" fn look(mut isolate: v8::UnsafeRawIsolatePtr, _: *mut c_void) {
    let isolate = unsafe { v8::Isolate::ref_from_raw_isolate_ptr_mut(&mut isolate) };
    let watchdog = isolate.get_slot::<Watchdog>().expect("set at startup");
    let context = watchdog.context.clone();
    let running = {
        v8::scope!(let scope, isolate);
        let context = v8::Local::new(scope, context);
        let scope = &mut v8::ContextScope::new(scope, context);
        let owner = scope.get_continuation_preserved_embedder_data();
        v8::Local::<v8::String>::try_from(owner)
            .ok()
            .map(|owner| owner.to_rust_string_lossy(scope))
    };
    let watchdog = isolate.get_slot_mut::<Watchdog>().expect("set at startup");
    let left = watchdog.limit.saturating_sub(watchdog.began.elapsed());
    let late = left.is_zero();
    if late {
        watchdog.stopped = Some(running);
    }
    let _ = watchdog
        .looks
        .send(if late { watchdog.limit } else { left });
    if late {
        isolate.terminate_execution();
    }
}
