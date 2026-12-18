use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use futures_lite::StreamExt;
use luft_identity::permissions;
use serde_json::json;
use settings::Snapshot;
use zbus::fdo::{self, DBusProxy};
use zbus::message::Header;
use zbus::{Connection, interface, proxy};

use super::asking::Asking;
use super::sharing::now;

pub(crate) const PATH: &str = "/org/freedesktop/GeoClue2/Agent";
const GEOCLUE: &str = "org.freedesktop.GeoClue2";
const AGENT_ID: &str = "gnome-shell";
const TABLE: &str = "location";
const ENABLED: &str = "/org/gnome/system/location/enabled";
const MAX_ACCURACY: &str = "/org/gnome/system/location/max-accuracy-level";
const REASON: &str = "X-Geoclue-Reason";
const LEVELS: [(&str, u32); 6] = [
    ("NONE", 0),
    ("COUNTRY", 1),
    ("CITY", 4),
    ("NEIGHBORHOOD", 5),
    ("STREET", 6),
    ("EXACT", 8),
];

#[proxy(
    interface = "org.freedesktop.GeoClue2.Manager",
    default_service = "org.freedesktop.GeoClue2",
    default_path = "/org/freedesktop/GeoClue2/Manager"
)]
trait Manager {
    fn add_agent(&self, id: &str) -> zbus::Result<()>;
}

fn level_of(name: &str) -> u32 {
    LEVELS
        .iter()
        .find(|(level, _)| level.eq_ignore_ascii_case(name))
        .map_or(0, |(_, level)| *level)
}

fn name_of(level: u32) -> &'static str {
    LEVELS
        .iter()
        .find(|(_, known)| *known == level)
        .map_or("NONE", |(name, _)| name)
}

pub(crate) fn allowed_level() -> u32 {
    let settings = Snapshot::current();
    if !settings.flag(ENABLED, false) {
        return 0;
    }
    level_of(
        &settings
            .text(MAX_ACCURACY)
            .unwrap_or_else(|| "exact".into()),
    )
}

fn valid_desktop_id(app: &str) -> bool {
    !app.is_empty() && app != "." && app != ".." && !app.contains(['/', '\0'])
}

fn desktop_file(app: &str) -> Option<PathBuf> {
    if !valid_desktop_id(app) {
        return None;
    }
    let home = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".local/share")));
    let system = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    home.into_iter()
        .chain(
            system
                .split(':')
                .filter(|dir| !dir.is_empty())
                .map(PathBuf::from),
        )
        .map(|dir| dir.join("applications").join(format!("{app}.desktop")))
        .find(|file| file.is_file())
}

fn locales() -> Vec<String> {
    let Some(locale) = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
    else {
        return Vec::new();
    };
    let bare = locale
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .to_owned();
    let language = bare.split('_').next().unwrap_or_default().to_owned();
    [bare, language]
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect()
}

fn reason(file: &Path) -> String {
    let Ok(text) = fs::read_to_string(file) else {
        return String::new();
    };
    let mut inside = false;
    let mut found: Vec<(String, String)> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[Desktop Entry]";
        } else if inside && let Some((key, value)) = line.split_once('=') {
            found.push((key.trim().to_owned(), value.trim().to_owned()));
        }
    }
    let wanted = locales()
        .into_iter()
        .map(|locale| format!("{REASON}[{locale}]"))
        .chain([REASON.to_owned()]);
    wanted
        .into_iter()
        .find_map(|key| {
            found
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value.clone())
        })
        .unwrap_or_default()
}

/// Geoclue's agent: asks the person before an app learns where they are,
/// and keeps the answer in the permission store.
pub(crate) struct Agent {
    pub(crate) session: Connection,
    pub(crate) asking: Arc<Asking>,
}

impl Agent {
    async fn saved(&self, app: &str) -> Option<u32> {
        let apps = permissions::lookup(&self.session, TABLE, TABLE)
            .await
            .ok()?;
        Some(level_of(apps.get(app)?.first()?))
    }

    async fn ask(&self, app: &str, reason: String, wanted: u32) -> u32 {
        let asked = json!({ "kind": "location", "appId": app, "reason": reason });
        match self.asking.show(&asked).await {
            Ok(said) if said["allow"] == true => wanted,
            _ => 0,
        }
    }
}

#[interface(name = "org.freedesktop.GeoClue2.Agent")]
impl Agent {
    async fn authorize_app(
        &self,
        desktop_id: String,
        req_accuracy_level: u32,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<(bool, u32)> {
        let geoclue_uid = nix::unistd::User::from_name("geoclue")
            .ok()
            .flatten()
            .map(|user| user.uid.as_raw())
            .ok_or_else(|| fdo::Error::AccessDenied(GEOCLUE.into()))?;
        crate::service::require_owner(GEOCLUE, geoclue_uid, &header, connection).await?;
        let Some(file) = desktop_file(&desktop_id) else {
            return Ok((false, 0));
        };
        let saved = self.saved(&desktop_id).await;
        let mut level = match saved {
            Some(level) => level,
            None => {
                self.ask(&desktop_id, reason(&file), req_accuracy_level)
                    .await
            }
        };
        if level != 0 {
            level = level.min(allowed_level());
        }
        if saved.is_none() {
            let since = now().to_string();
            let kept = permissions::set_values(
                &self.session,
                &permissions::Permission {
                    table: TABLE,
                    id: TABLE,
                },
                &desktop_id,
                &[name_of(level), &since],
            )
            .await;
            if let Err(error) = kept {
                eprintln!("guard: the location answer for {desktop_id} wasn't kept: {error}");
            }
        }
        Ok((level != 0, level))
    }

    #[zbus(property)]
    fn max_accuracy_level(&self) -> u32 {
        allowed_level()
    }
}

/// Tells Geoclue the guard is its agent, again whenever Geoclue restarts.
pub(crate) async fn register(system: Connection) {
    let registered = async {
        let mut owners = pin!(
            DBusProxy::new(&system)
                .await?
                .receive_name_owner_changed_with_args(&[(0, GEOCLUE)])
                .await?
        );
        loop {
            if let Err(error) = ManagerProxy::new(&system).await?.add_agent(AGENT_ID).await {
                eprintln!("guard: Geoclue doesn't take the guard as its agent: {error}");
            }
            loop {
                match owners.next().await {
                    None => return zbus::Result::Ok(()),
                    Some(change) if change.args().is_ok_and(|args| args.new_owner.is_some()) => {
                        break;
                    }
                    Some(_) => {}
                }
            }
        }
    };
    if let Err(error) = registered.await {
        eprintln!("guard: Geoclue isn't followed: {error}");
    }
}

/// Tells Geoclue when the location settings allow a different accuracy.
pub(crate) fn settings_changed(system: &Connection, announced: &AtomicU32) {
    let level = allowed_level();
    if announced.swap(level, Ordering::Relaxed) == level {
        return;
    }
    let emitted = zbus::block_on(async {
        let agent = system.object_server().interface::<_, Agent>(PATH).await?;
        agent
            .get()
            .await
            .max_accuracy_level_changed(agent.signal_emitter())
            .await
    });
    if let Err(error) = emitted {
        eprintln!("guard: Geoclue wasn't told the allowed accuracy: {error}");
    }
}
