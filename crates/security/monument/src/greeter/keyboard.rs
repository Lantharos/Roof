use std::collections::HashMap;

use settings::Changes;
use zbus::{Connection, OwnedVariant};
use zgvariant::Variant;

const LOCALE: &str = "org.freedesktop.locale1";
const LOCALE_PATH: &str = "/org/freedesktop/locale1";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const SOURCES: &str = "/org/gnome/desktop/input-sources/sources";
const OPTIONS: &str = "/org/gnome/desktop/input-sources/xkb-options";
const MODEL: &str = "/org/gnome/desktop/input-sources/xkb-model";
const NUM_LOCK: &str = "/org/gnome/desktop/peripherals/keyboard/numlock-state";

/// Types with the computer's own keyboard layouts, as set up for every
/// account, and turns Num Lock on or off as the login screen's settings ask.
pub(super) async fn follow_system(
    system: &Connection,
    session: &Connection,
    num_lock: bool,
) -> zbus::Result<()> {
    let properties: HashMap<String, OwnedVariant> = system
        .call_method(
            Some(LOCALE),
            LOCALE_PATH,
            Some(PROPERTIES),
            "GetAll",
            &(LOCALE,),
        )
        .await?
        .body()
        .deserialize()?;
    let text = |key: &str| {
        properties
            .get(key)
            .and_then(|value| String::try_from(value.clone()).ok())
            .unwrap_or_default()
    };
    let mut changes: Changes = HashMap::from([(NUM_LOCK.into(), Some(Variant::from(num_lock)))]);
    let sources = sources(&text("X11Layout"), &text("X11Variant"));
    if !sources.is_empty() {
        let options: Vec<String> = text("X11Options")
            .split(',')
            .filter(|option| !option.is_empty())
            .map(String::from)
            .collect();
        changes.insert(SOURCES.into(), Some(Variant::from(sources)));
        changes.insert(OPTIONS.into(), Some(Variant::from(options)));
        changes.insert(MODEL.into(), Some(Variant::from(text("X11Model"))));
    }
    settings::change(session, &changes).await
}

fn sources(layouts: &str, variants: &str) -> Vec<(String, String)> {
    let mut variants = variants.split(',');
    layouts
        .split(',')
        .filter(|layout| !layout.is_empty())
        .map(|layout| {
            let source = match variants.next().filter(|variant| !variant.is_empty()) {
                Some(variant) => format!("{layout}+{variant}"),
                None => layout.to_owned(),
            };
            ("xkb".to_owned(), source)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_layouts_with_their_variants() {
        let xkb = |id: &str| ("xkb".to_owned(), id.to_owned());
        assert_eq!(sources("de,us", ",intl"), [xkb("de"), xkb("us+intl")]);
        assert_eq!(sources("hr", ""), [xkb("hr")]);
        assert!(sources("", "").is_empty());
    }
}
