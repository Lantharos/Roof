use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use settings::Changes;
use zbus::Connection;
use zgvariant::Variant;

use super::state::{State, read_json};

const GREETER: &str = "com.lantharos.Greeter1";
const GREETER_PATH: &str = "/com/lantharos/Greeter1";
const BACKGROUND: &str = "/org/gnome/desktop/background/";
const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";
const KESTREL: &str = "/com/lantharos/luft/";
const LOCK_KEYS: [&str; 6] = [
    "lock-screen-clock",
    "lock-screen-clock-color",
    "lock-screen-date",
    "lock-screen-material",
    "lock-screen-clock-place",
    "lock-screen-sign-in-place",
];
const CLOCK_SIZE: &str = "lock-screen-clock-size";
const ROUNDED: &str = "rounded-window-corners";

type LockStyle = (String, String, String, String, String, String, f64);
type Style = (String, u32, bool, LockStyle);

/// Dresses the login screen in the look `uid` picked: their light or dark
/// style, lock screen and wallpaper, written to the login screen's own
/// settings so everything that follows them changes along. Says which
/// wallpapers it hung, and how long until the style changes by itself.
pub(super) async fn show(
    system: &Connection,
    session: &Connection,
    state: &State,
    uid: Option<u32>,
) -> zbus::Result<(Vec<PathBuf>, Option<Duration>)> {
    let style = match uid {
        Some(uid) => Some(current_style(system, uid).await?),
        None => None,
    };
    let mut changes: Changes = HashMap::new();
    let wallpapers = state.wallpapers(uid);
    for (suffix, path) in [
        ("", wallpapers.as_ref().map(|shown| &shown.light)),
        ("-dark", wallpapers.as_ref().map(|shown| &shown.dark)),
    ] {
        let focus = path.and_then(|path| {
            let sidecar = read_json(&path.with_extension("json"));
            let point = &sidecar["focus"];
            Some(Variant::from((point[0].as_f64()?, point[1].as_f64()?)))
        });
        changes.insert(format!("{KESTREL}wallpaper-focus{suffix}"), focus);
    }
    let uri = |path: &std::path::Path| Variant::from(format!("file://{}", path.display()));
    changes.insert(
        format!("{BACKGROUND}picture-uri"),
        wallpapers.as_ref().map(|shown| uri(&shown.light)),
    );
    changes.insert(
        format!("{BACKGROUND}picture-uri-dark"),
        wallpapers.as_ref().map(|shown| uri(&shown.dark)),
    );
    changes.insert(
        format!("{BACKGROUND}picture-options"),
        Some(Variant::from("zoom")),
    );
    let until_change = style.as_ref().map(|(_, seconds, _, _)| *seconds);
    match style {
        Some((scheme, _, rounded, lock)) => {
            let scheme = if scheme == "light" {
                "default"
            } else {
                "prefer-dark"
            };
            changes.insert(COLOR_SCHEME.into(), Some(Variant::from(scheme)));
            changes.insert(format!("{KESTREL}{ROUNDED}"), Some(Variant::from(rounded)));
            let (clock, color, date, material, clock_place, sign_in_place, size) = lock;
            for (key, value) in
                LOCK_KEYS
                    .iter()
                    .zip([clock, color, date, material, clock_place, sign_in_place])
            {
                changes.insert(format!("{KESTREL}{key}"), Some(Variant::from(value)));
            }
            changes.insert(format!("{KESTREL}{CLOCK_SIZE}"), Some(Variant::from(size)));
        }
        None => {
            for key in LOCK_KEYS.iter().chain([&CLOCK_SIZE, &ROUNDED]) {
                changes.insert(format!("{KESTREL}{key}"), None);
            }
        }
    }
    settings::change(session, &changes).await?;
    let hung = wallpapers.map_or_else(Vec::new, |shown| vec![shown.light, shown.dark]);
    let until_change = until_change
        .filter(|seconds| *seconds > 0)
        .map(|seconds| Duration::from_secs(seconds.into()));
    Ok((hung, until_change))
}

async fn current_style(system: &Connection, uid: u32) -> zbus::Result<Style> {
    system
        .call_method(
            Some(GREETER),
            GREETER_PATH,
            Some(GREETER),
            "CurrentStyle",
            &(uid,),
        )
        .await?
        .body()
        .deserialize()
}
