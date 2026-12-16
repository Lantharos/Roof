use std::cell::Cell;

use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::operation;

pub fn connect(name: &str) -> Option<(Mainloop, Context)> {
    let mut mainloop = Mainloop::new()?;
    let mut context = Context::new(&mainloop, name)?;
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

pub fn wait<T: ?Sized>(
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
