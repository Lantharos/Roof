use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use i18n::t;
use status::bus;
use status::signals::Signals;
use zbus::fdo::DBusProxy;
use zbus::message::Type;
use zbus::names::BusName;
use zbus::{Connection, MatchRule, OwnedVariant};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const SYSTEM_ICON: &str = "emblem-system-symbolic";
const IMAGE: &str = "image-path";
const SYSTEM_SCOPE: &str = "x-gnome-privacy-scope";
const CRITICAL: u8 = 2;
const NEVER_EXPIRES: i32 = -1;
const SETTINGS: &str = "luft-settings:";

#[derive(Clone, Debug)]
pub(crate) enum Action {
    OpenSettings(&'static str),
    KillUnit(String),
}

pub(crate) struct Notice {
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) icon: String,
    pub(crate) system: bool,
    pub(crate) critical: bool,
    pub(crate) clicked: Option<Action>,
    pub(crate) buttons: Vec<(String, Action)>,
}

impl Notice {
    pub(crate) fn new(
        title: impl Into<String>,
        body: impl Into<String>,
        icon: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            icon: icon.into(),
            system: true,
            critical: false,
            clicked: None,
            buttons: Vec::new(),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Notices {
    bus: Connection,
    waiting: Arc<Mutex<HashMap<u32, HashMap<String, Action>>>>,
}

impl Notices {
    pub(crate) async fn follow(bus: Connection) -> zbus::Result<Self> {
        let notices = Self {
            bus,
            waiting: Arc::default(),
        };
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(NAME)
            .interface(NAME)
            .path(PATH)
            .build()?;
        let mut signals = Signals::follow(&notices.bus, [rule]).await?;
        let following = notices.clone();
        std::thread::Builder::new()
            .name("notices-notices".into())
            .spawn(move || {
                zbus::block_on(async {
                    while let Ok(signal) = signals.next().await {
                        signals.during(following.heard(&signal)).await;
                    }
                });
            })?;
        Ok(notices)
    }

    async fn heard(&self, signal: &zbus::Message) {
        let header = signal.header();
        match header.member().map(|member| member.as_str()) {
            Some("ActionInvoked") => {
                let Ok((id, key)) = signal.body().deserialize::<(u32, String)>() else {
                    return;
                };
                let action = self
                    .waiting()
                    .get(&id)
                    .and_then(|actions| actions.get(&key).cloned());
                if let Some(action) = action {
                    self.run(action).await;
                }
            }
            Some("NotificationClosed") => {
                if let Ok((id, _)) = signal.body().deserialize::<(u32, u32)>() {
                    self.waiting().remove(&id);
                }
            }
            _ => {}
        }
    }

    fn waiting(&self) -> std::sync::MutexGuard<'_, HashMap<u32, HashMap<String, Action>>> {
        self.waiting.lock().expect("never poisoned")
    }

    async fn run(&self, action: Action) {
        match action {
            Action::OpenSettings(page) => {
                adler_apps::open(&format!("{SETTINGS}{page}"), None);
            }
            Action::KillUnit(unit) => crate::memory::units::kill(&self.bus, &unit).await,
        }
    }

    pub(crate) fn bus(&self) -> &Connection {
        &self.bus
    }

    /// Waits until something can show notifications, which at sign-in is a moment after this
    /// starts.
    pub(crate) async fn shell(&self) -> zbus::Result<()> {
        let mut owners = Signals::follow(&self.bus, [bus::owner(NAME)?]).await?;
        let bus = DBusProxy::new(&self.bus).await?;
        while !bus.name_has_owner(BusName::try_from(NAME)?).await? {
            owners.next().await?;
        }
        Ok(())
    }

    pub(crate) async fn show(&self, notice: Notice, replaces: u32) -> u32 {
        let mut actions = Vec::new();
        let mut keys = HashMap::new();
        if let Some(clicked) = notice.clicked {
            actions.extend(["default".to_owned(), String::new()]);
            keys.insert("default".to_owned(), clicked);
        }
        for (index, (label, action)) in notice.buttons.into_iter().enumerate() {
            let key = format!("button-{index}");
            actions.extend([key.clone(), label]);
            keys.insert(key, action);
        }
        let mut hints: HashMap<&str, OwnedVariant> = HashMap::new();
        if notice.system {
            hints.insert(
                SYSTEM_SCOPE,
                OwnedVariant::try_from(zbus::Variant::from("system")).expect("text fits a variant"),
            );
        }
        hints.insert(
            IMAGE,
            OwnedVariant::try_from(zbus::Variant::from(notice.icon.as_str()))
                .expect("text fits a variant"),
        );
        if notice.critical {
            hints.insert("urgency", OwnedVariant::from(CRITICAL));
        }
        let sent = self
            .bus
            .call_method(
                Some(NAME),
                PATH,
                Some(NAME),
                "Notify",
                &(
                    t!(crate::L10N, "messages-system-source"),
                    replaces,
                    SYSTEM_ICON,
                    notice.title.as_str(),
                    notice.body.as_str(),
                    actions,
                    hints,
                    NEVER_EXPIRES,
                ),
            )
            .await
            .and_then(|reply| reply.body().deserialize::<u32>());
        match sent {
            Ok(id) => {
                self.waiting().insert(id, keys);
                id
            }
            Err(error) => {
                eprintln!("notices: a notification wasn't shown: {error}");
                0
            }
        }
    }

    pub(crate) async fn withdraw(&self, id: u32) {
        self.waiting().remove(&id);
        let _ = self
            .bus
            .call_method(Some(NAME), PATH, Some(NAME), "CloseNotification", &(id,))
            .await;
    }
}

/// Whether this is the first time `mark` was told about under `file` in the state folder, which
/// remembers it.
pub(crate) fn first_time(file: &str, mark: &str) -> bool {
    let Some(state) = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".local/state")))
    else {
        return false;
    };
    let remembered = state.join(file);
    if fs::read_to_string(&remembered).is_ok_and(|told| told.trim() == mark) {
        return false;
    }
    if let Some(folder) = remembered.parent() {
        let _ = fs::create_dir_all(folder);
    }
    if let Err(error) = fs::write(&remembered, format!("{mark}\n")) {
        eprintln!("notices: {file} wasn't remembered: {error}");
    }
    true
}
