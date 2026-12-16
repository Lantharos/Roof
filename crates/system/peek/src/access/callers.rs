use super::processes::{process_unit, stat_of};

const USER_MANAGER: &str = "/init.scope";

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Caller {
    pub(crate) unit: String,
}

/// The unit that runs `pid`, or the owner of a program peek started when
/// one of the processes it descends from is one.
pub(crate) fn identify(pid: u32, launched_by: impl Fn(&str) -> Option<Caller>) -> Option<Caller> {
    let mut own = None;
    let mut current = pid;
    while current > 1 {
        let Some(unit) = process_unit(current).filter(|unit| !unit.ends_with(USER_MANAGER)) else {
            break;
        };
        if let Some(owner) = launched_by(&unit) {
            return Some(owner);
        }
        own.get_or_insert(unit);
        current = stat_of(current).map_or(0, |stat| stat.parent);
    }
    own.map(|unit| Caller { unit })
}
