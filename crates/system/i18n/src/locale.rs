use std::env;
use std::io;

use luft_i18n::{PSEUDO_LOCALE, SOURCE_LOCALE, bcp47, negotiate, overridden, requested};
use settings::Snapshot;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chosen {
    pub language: String,
    pub region: String,
    pub input_methods: bool,
}

impl Chosen {
    pub fn before_account() -> io::Result<Self> {
        let settings = Snapshot::current();
        Ok(Self {
            language: String::new(),
            region: settings.region(),
            input_methods: settings.has_input_methods(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locale {
    pub language: &'static str,
    pub formats: String,
}

impl Locale {
    pub fn of(chosen: &Chosen) -> Self {
        let language = if overridden() {
            negotiate(&requested())
        } else {
            let mut wanted: Vec<String> = bcp47(&chosen.language).into_iter().collect();
            wanted.extend(requested());
            negotiate(&wanted)
        };
        Self {
            language,
            formats: formats(chosen, language),
        }
    }

    pub fn is_english(&self) -> bool {
        matches!(self.language, SOURCE_LOCALE | PSEUDO_LOCALE)
    }
}

fn variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn formats(chosen: &Chosen, language: &str) -> String {
    if let Some(locale) = variable("LUFT_LOCALE") {
        return locale;
    }
    [&chosen.region, &chosen.language]
        .into_iter()
        .find(|name| !name.is_empty())
        .cloned()
        .or_else(|| ["LC_ALL", "LC_TIME", "LANG"].into_iter().find_map(variable))
        .and_then(|named| bcp47(&named))
        .unwrap_or_else(|| language.to_owned())
}
