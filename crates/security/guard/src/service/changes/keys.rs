use super::Error;
use super::catalogue::model::Setting;
use gio::prelude::*;
use gio::{Settings, SettingsSchemaKey, SettingsSchemaSource};
use serde_json::Value;
use std::collections::BTreeSet;

mod values {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../luft/packages/web/settings-catalogue/values.rs"
    ));
}

pub(super) struct Key<'a> {
    pub name: &'a str,
    key: &'a str,
    schema: SettingsSchemaKey,
    settings: Settings,
}

impl<'a> Key<'a> {
    pub fn open(name: &'a str) -> Result<Self, Error> {
        let missing = || {
            Error::Invalid(i18n::t!(
                crate::L10N,
                "changes-error-missing",
                setting = name
            ))
        };
        let (group, key) = name.split_once(' ').ok_or_else(missing)?;
        let source = SettingsSchemaSource::default().ok_or_else(missing)?;
        let found = source
            .lookup(group, true)
            .filter(|s| s.has_key(key))
            .ok_or_else(missing)?;
        let settings = Settings::new_full(&found, None::<&gio::SettingsBackend>, None);
        Ok(Self {
            name,
            key,
            schema: found.key(key),
            settings,
        })
    }
    fn read(&self) -> Value {
        values::to_json(&self.settings.value(self.key))
    }

    pub fn previous(&self) -> Option<String> {
        self.settings
            .user_value(self.key)
            .map(|v| v.print(true).to_string())
    }

    fn checked(&self, value: &Value) -> Result<Option<gio::glib::Variant>, Error> {
        if !self.settings.is_writable(self.key) {
            return Err(Error::Invalid(i18n::t!(
                crate::L10N,
                "changes-error-managed",
                setting = self.name
            )));
        }
        if value.is_null() {
            return Ok(None);
        }
        values::from_json(value, &self.schema.value_type())
            .filter(|v| self.schema.range_check(v))
            .map(Some)
            .ok_or_else(|| {
                Error::Invalid(i18n::t!(
                    crate::L10N,
                    "changes-error-value",
                    setting = self.name
                ))
            })
    }

    pub fn write(&self, value: &Value) -> Result<(), Error> {
        match self.checked(value)? {
            Some(v) => self
                .settings
                .set_value(self.key, &v)
                .map_err(|e| Error::Failed(e.to_string())),
            None => {
                self.settings.reset(self.key);
                Ok(())
            }
        }
    }
}

pub(super) fn writes<'a>(
    setting: &'a Setting,
    value: &'a Value,
) -> Result<Vec<(&'a str, &'a Value)>, Error> {
    if let Some(key) = &setting.key {
        return Ok(vec![(key, value)]);
    }
    let option = setting
        .options
        .iter()
        .find(|o| o.value == *value)
        .ok_or_else(|| {
            Error::Invalid(i18n::t!(
                crate::L10N,
                "changes-error-value",
                setting = setting.id.as_str()
            ))
        })?;
    Ok(option
        .set
        .iter()
        .map(|(name, v)| (name.as_str(), v))
        .collect())
}

pub(super) fn current(
    setting: &Setting,
    value: &Value,
    used: &mut BTreeSet<String>,
) -> Result<Value, Error> {
    for (name, next) in writes(setting, value)? {
        if !used.insert(name.to_owned()) {
            return Err(Error::Invalid(i18n::t!(
                crate::L10N,
                "changes-error-twice",
                setting = name
            )));
        }
        Key::open(name)?.checked(next)?;
    }
    if let Some(key) = &setting.key {
        return Ok(Key::open(key)?.read());
    }
    for option in &setting.options {
        let mut matches = true;
        for (key, condition) in &option.when {
            if !condition.holds(&Key::open(key)?.read()) {
                matches = false;
                break;
            }
        }
        if matches {
            return Ok(option.value.clone());
        }
    }
    Ok(Value::Null)
}
