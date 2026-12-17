use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use serde_json::Value;
use unic_langid::LanguageIdentifier;

const SOURCE: &str = "en";

type Bundle = FluentBundle<FluentResource>;

pub struct Catalog {
    chosen: Option<Bundle>,
    english: Bundle,
}

#[derive(Default)]
pub struct Translations {
    catalogs: HashMap<u64, Catalog>,
    next: u64,
}

fn requested() -> Vec<String> {
    if let Ok(locale) = env::var("LUFT_LOCALE") {
        return vec![locale];
    }
    let mut names: Vec<String> = env::var("LANGUAGE")
        .unwrap_or_default()
        .split(':')
        .map(str::to_owned)
        .collect();
    names.extend(
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|name| env::var(name).ok()),
    );
    names
        .into_iter()
        .filter_map(|name| {
            let tag = name.split(['.', '@']).next()?.replace('_', "-");
            (!tag.is_empty() && tag != "C" && tag != "POSIX").then_some(tag)
        })
        .collect()
}

fn bundle(folder: &Path, locale: &str) -> Option<Bundle> {
    let mut names: Vec<_> = fs::read_dir(folder.join(locale))
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ending| ending == "ftl"))
        .collect();
    names.sort();
    let language: LanguageIdentifier = locale.parse().unwrap_or_default();
    let mut bundle = FluentBundle::new(vec![language]);
    bundle.set_use_isolating(false);
    for name in names {
        let Ok(text) = fs::read_to_string(&name) else {
            continue;
        };
        let resource = FluentResource::try_new(text).unwrap_or_else(|(partial, _)| partial);
        bundle.add_resource_overriding(resource);
    }
    Some(bundle)
}

impl Translations {
    pub fn load(&mut self, folder: &str) -> Value {
        let folder = Path::new(folder).join("locales");
        let chosen = requested().into_iter().find_map(|locale| {
            let language = locale.split('-').next().unwrap_or_default().to_owned();
            [locale, language]
                .into_iter()
                .find_map(|tried| (tried != SOURCE).then(|| bundle(&folder, &tried)).flatten())
        });
        let english = bundle(&folder, SOURCE).unwrap_or_else(|| FluentBundle::new(vec![]));
        let locale = chosen
            .as_ref()
            .and_then(|bundle| bundle.locales.first().map(ToString::to_string))
            .unwrap_or_else(|| SOURCE.into());
        self.next += 1;
        self.catalogs.insert(self.next, Catalog { chosen, english });
        serde_json::json!({ "handle": self.next, "locale": locale })
    }

    pub fn forget(&mut self, handle: u64) {
        self.catalogs.remove(&handle);
    }

    pub fn has(&self, handle: u64, id: &str) -> bool {
        self.catalogs.get(&handle).is_some_and(|catalog| {
            catalog
                .bundles()
                .any(|bundle| pattern(bundle, id).is_some())
        })
    }

    pub fn format(&self, handle: u64, id: &str, args: &Value) -> String {
        let Some(catalog) = self.catalogs.get(&handle) else {
            return id.to_owned();
        };
        let arguments = args.as_object().map(|args| {
            let mut arguments = FluentArgs::new();
            for (name, value) in args {
                match value {
                    Value::Number(number) => arguments.set(
                        name.as_str(),
                        FluentValue::from(number.as_f64().unwrap_or_default()),
                    ),
                    Value::String(text) => {
                        arguments.set(name.as_str(), FluentValue::from(text.as_str()))
                    }
                    other => arguments.set(name.as_str(), FluentValue::from(other.to_string())),
                }
            }
            arguments
        });
        catalog
            .bundles()
            .find_map(|bundle| {
                let pattern = pattern(bundle, id)?;
                let mut errors = Vec::new();
                Some(
                    bundle
                        .format_pattern(pattern, arguments.as_ref(), &mut errors)
                        .into_owned(),
                )
            })
            .unwrap_or_else(|| id.to_owned())
    }
}

impl Catalog {
    fn bundles(&self) -> impl Iterator<Item = &Bundle> {
        self.chosen.iter().chain([&self.english])
    }
}

fn pattern<'b>(bundle: &'b Bundle, id: &str) -> Option<&'b fluent_syntax::ast::Pattern<&'b str>> {
    let (message, attribute) = id
        .split_once('.')
        .map_or((id, None), |(message, attribute)| {
            (message, Some(attribute))
        });
    let found = bundle.get_message(message)?;
    match attribute {
        Some(attribute) => found
            .get_attribute(attribute)
            .map(|attribute| attribute.value()),
        None => found.value(),
    }
}
