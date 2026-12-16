mod callers;
mod developer;
mod grants;
mod launches;
mod lifetime;
mod processes;
mod prompt;
mod scopes;
mod screen;
mod sharing;

pub(crate) use callers::{Caller, identify};
pub(crate) use developer::turned_on as developer_tools_on;
pub(crate) use grants::WindowAccess;
pub(crate) use launches::Launch;
pub(crate) use processes::cgroup_of;
pub(crate) use screen::Screen;
pub(crate) use sharing::follow_revoked;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) enum Level {
    See,
    Use,
}

impl Level {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::See => "see",
            Self::Use => "use",
        }
    }
}
