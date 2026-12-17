use settings::Snapshot;

use super::daemon::{CRITICAL, LOW};

const RULES: &str = "/com/lantharos/kestrel/notifications/application";

fn choice(app: &str) -> Option<String> {
    let id = app.strip_suffix(".desktop").unwrap_or(app);
    let mut key = String::with_capacity(id.len());
    for c in id.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            key.push(c);
        } else if !key.ends_with('-') {
            key.push('-');
        }
    }
    Snapshot::current().text(&format!("{RULES}/{key}/sound"))
}

pub(super) fn select(
    app: &str,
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
    match choice(app).as_deref() {
        Some("luft") => (Some(standard()), false),
        Some("none") => (None, false),
        _ if silent => (None, false),
        Some("app") => (requested, false),
        _ if requested.is_some() => (requested, false),
        _ => (Some(standard()), true),
    }
}
