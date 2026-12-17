use super::daemon::{CRITICAL, LOW};

pub(super) fn select(
    choice: Option<&str>,
    urgency: u8,
    silent: bool,
    requested: Option<String>,
) -> (Option<String>, bool) {
    let standard = || {
        match urgency {
            LOW => "dialog-information",
            CRITICAL => "dialog-warning",
            _ => "message-new-instant",
        }
        .to_owned()
    };
    match choice {
        Some("luft") => (Some(standard()), false),
        Some("none") => (None, false),
        _ if silent => (None, false),
        Some("app") => (requested, false),
        _ if requested.is_some() => (requested, false),
        _ => (Some(standard()), true),
    }
}
