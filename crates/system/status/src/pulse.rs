use std::cell::Cell;
use std::io;

use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::operation;

use crate::{folders, socket};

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

/// Takes in what arrived since a connection was last used, such as its end.
pub fn catch_up(mainloop: &mut Mainloop) {
    while matches!(mainloop.iterate(false), IterateResult::Success(handled) if handled > 0) {}
}

/// Follows the sound server, and again each time it went away. `follow` returns when its connection
/// ends, and whether it had one.
pub fn follow(follow: impl FnMut() -> bool) -> io::Result<()> {
    socket::follow(&folders::runtime().join("pulse/native"), follow)
}

/// Answers a connection until it ends.
pub fn run(mainloop: &mut Mainloop, context: &Context) {
    while matches!(mainloop.iterate(true), IterateResult::Success(_))
        && context.get_state() == State::Ready
    {}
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
