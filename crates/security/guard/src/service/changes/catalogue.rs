use i18n::{Localizer, localizer};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;
use zbus::{Connection, OwnedVariant, Variant, proxy};

use super::{Error, keys};
pub(super) mod model {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../luft/packages/web/settings-catalogue/model.rs"
    ));
}
use model::{Declared, Setting};

static LABELS: Localizer = localizer!(
    "../../../../luft/apps/system/settings/locales",
    [
        "connections",
        "devices",
        "personalization",
        "protection",
        "settings",
        "system"
    ]
);
static PAGES: Localizer = localizer!(
    "../../../../luft/packages/web/settings-pages/locales",
    ["pages"]
);
#[derive(Deserialize)]
struct Catalogue {
    settings: Vec<Setting>,
}
static SETTINGS: LazyLock<Vec<Setting>> = LazyLock::new(|| {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../luft/packages/web/settings-catalogue/catalogue.json"
    ));
    serde_json::from_str::<Catalogue>(source)
        .expect("valid settings catalogue")
        .settings
});

#[proxy(
    interface = "com.lantharos.CrashReports1",
    default_service = "com.lantharos.CrashReports1",
    default_path = "/com/lantharos/CrashReports1"
)]
pub(super) trait Reports {
    #[zbus(property)]
    fn choice(&self) -> zbus::Result<String>;
    fn set_choice(&self, choice: &str) -> zbus::Result<()>;
}

pub(super) struct Change {
    pub setting: &'static Setting,
    pub value: Value,
    pub old: Value,
    pub sent: OwnedVariant,
}

pub(super) struct Batch {
    pub changes: Vec<Change>,
    pub system: Option<Connection>,
}

const SYSTEM: &str = "com.lantharos.Changes1";
pub(super) async fn proxy(system: &Connection) -> zbus::Result<zbus::Proxy<'_>> {
    zbus::Proxy::new(system, SYSTEM, "/com/lantharos/Changes1", SYSTEM).await
}

fn plain(value: &Variant<'_>) -> Result<Value, Error> {
    match value {
        Variant::Bool(v) => Ok(json!(v)),
        Variant::Str(v) => Ok(json!(v.as_str())),
        Variant::I64(v) => Ok(json!(v)),
        Variant::F64(v) if v.is_finite() => Ok(json!(v)),
        _ => Err(Error::Invalid(i18n::t!(crate::L10N, "changes-error-type"))),
    }
}

fn validate(setting: &Setting, value: &Value) -> Result<(), Error> {
    let valid = match setting.declared {
        Some(Declared::Choice) => setting.options.iter().any(|o| o.value == *value),
        Some(Declared::Switch) => value.is_boolean(),
        Some(Declared::Text) => value.as_str().is_some_and(|s| !s.trim().is_empty()),
        None => setting.key.is_some(),
    };
    if !valid
        || setting.range.is_some_and(|range| {
            !value
                .as_f64()
                .is_some_and(|n| (range.min..=range.max).contains(&n))
        })
        || (!setting.options.is_empty()
            && !value.is_boolean()
            && !setting.options.iter().any(|o| o.value == *value))
    {
        return Err(Error::Invalid(i18n::t!(
            crate::L10N,
            "changes-error-value",
            setting = setting.id.as_str()
        )));
    }
    Ok(())
}

fn prepare(input: Vec<(String, OwnedVariant)>) -> Result<Vec<Change>, Error> {
    if input.is_empty() {
        return Err(Error::Invalid(i18n::t!(crate::L10N, "changes-error-empty")));
    }
    let mut ids = BTreeSet::new();
    let mut used = BTreeSet::new();
    let mut changes = Vec::new();
    for (id, sent) in input {
        let setting = SETTINGS.iter().find(|s| s.id == id).ok_or_else(|| {
            Error::Invalid(i18n::t!(
                crate::L10N,
                "changes-error-unknown",
                setting = id.as_str()
            ))
        })?;
        if !ids.insert(&setting.id) {
            return Err(Error::Invalid(i18n::t!(
                crate::L10N,
                "changes-error-twice",
                setting = id.as_str()
            )));
        }
        let value = plain(&sent)?;
        validate(setting, &value)?;
        let old = if setting.system.is_none() && setting.service.is_none() {
            keys::current(setting, &value, &mut used)?
        } else {
            Value::Null
        };
        changes.push(Change {
            setting,
            value,
            old,
            sent,
        });
    }
    Ok(changes)
}

pub(super) async fn read(
    bus: &Connection,
    input: Vec<(String, OwnedVariant)>,
) -> Result<Batch, Error> {
    let mut changes = blocking::unblock(move || prepare(input)).await?;
    let names: Vec<_> = changes
        .iter()
        .filter_map(|c| c.setting.system.as_deref())
        .collect();
    let system = if names.is_empty() {
        None
    } else {
        let system = Connection::system().await?;
        let read: Vec<(String, OwnedVariant)> =
            proxy(&system).await?.call("Read", &(names,)).await?;
        let values: HashMap<_, _> = read.into_iter().collect();
        for change in &mut changes {
            if let Some(name) = &change.setting.system {
                let old = values.get(name).ok_or_else(|| {
                    Error::Failed(i18n::t!(
                        crate::L10N,
                        "changes-error-read",
                        setting = name.as_str()
                    ))
                })?;
                change.old = plain(old)?;
            }
        }
        Some(system)
    };
    for change in &mut changes {
        if change.setting.service.as_deref() == Some("crash-reports") {
            change.old = json!(ReportsProxy::new(bus).await?.choice().await?);
        }
    }
    Ok(Batch { system, changes })
}

fn describe(setting: &Setting, value: &Value) -> Value {
    if let Some(choice) = setting.options.iter().find(|o| o.value == *value) {
        if let Some(id) = &choice.label {
            return json!(LABELS.t(id));
        }
        if let Some(name) = &choice.name {
            return json!(name);
        }
    }
    value.clone()
}

impl Batch {
    pub fn describe(&self) -> Value {
        let locale = crate::L10N.locale();
        LABELS.use_locale(locale);
        PAGES.use_locale(locale);
        let rows: Vec<_> = self.changes.iter().map(row).collect();
        json!({"kind":"changes","rows":rows,"administrator":self.system.is_some()})
    }
}

fn row(change: &Change) -> Value {
    let s = change.setting;
    let name = s
        .name
        .clone()
        .or_else(|| s.title.as_deref().map(|id| LABELS.t(id)))
        .unwrap_or_else(|| s.id.clone());
    let title = match &s.group {
        Some(group) => format!("{} · {name}", LABELS.t(group)),
        None => name,
    };
    let page = s
        .page
        .as_deref()
        .and_then(|p| p.rsplit('/').next())
        .map(|id| PAGES.t(&format!("settings-page-{id}")));
    let note = s
        .options
        .iter()
        .find(|o| o.value == change.value)
        .and_then(|o| o.note.as_deref())
        .map(|id| LABELS.t(id));
    json!({"page":page,"title":title,"note":note,"unit":s.unit,"from":describe(s,&change.old),"to":describe(s,&change.value)})
}
