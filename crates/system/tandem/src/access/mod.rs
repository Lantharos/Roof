mod callers;
mod grants;
mod launches;
mod lifetime;
mod processes;
mod prompt;
mod rest;
mod scopes;
mod screen;
mod sharing;
mod switch;

pub(crate) use callers::{Caller, identify};
pub(crate) use grants::WindowAccess;
pub(crate) use launches::Launch;
pub(crate) use processes::cgroup_of;
pub(crate) use screen::Screen;
pub(crate) use sharing::follow_revoked;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) enum Level {
    Private,
    See,
    Use,
}

impl Level {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Private => "private",
            Self::See => "see",
            Self::Use => "use",
        }
    }
}
