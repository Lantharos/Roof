use std::collections::BTreeMap;

use serde_json::{Value, json};
use tones::palette::{Colors, Scheme};

use super::Look;

fn sorted(colors: &Colors) -> BTreeMap<&str, &str> {
    colors
        .iter()
        .map(|(role, color)| (role.as_str(), color.as_str()))
        .collect()
}

fn scheme(scheme: &Scheme) -> Value {
    json!({ "colors": sorted(&scheme.colors), "terminal": sorted(&scheme.terminal) })
}

pub(super) fn json(look: &Look) -> String {
    let current = look.current();
    let exported = json!({
        "accentColor": look.accent,
        "accentName": look.accent_name,
        "dark": look.dark,
        "pureBlack": look.pure_black,
        "colors": sorted(&current.colors),
        "terminal": sorted(&current.terminal),
        "schemes": { "light": scheme(&look.light_scheme), "dark": scheme(&look.dark_scheme) },
    });
    format!("{exported:#}\n")
}

fn kebab(role: &str) -> String {
    role.chars()
        .flat_map(|letter| {
            letter
                .is_ascii_uppercase()
                .then_some('-')
                .into_iter()
                .chain([letter.to_ascii_lowercase()])
        })
        .collect()
}

fn properties(colors: &Colors, indent: &str) -> String {
    sorted(colors)
        .into_iter()
        .map(|(role, value)| format!("{indent}--luft-{}: {value};\n", kebab(role)))
        .collect()
}

pub(super) fn css(look: &Look) -> String {
    format!(
        ":root {{\n  --luft-accent: {};\n{}}}\n@media (prefers-color-scheme: dark) {{\n  :root {{\n{}  }}\n}}\n",
        look.accent,
        properties(&look.light_scheme.colors, "  "),
        properties(&look.dark_scheme.colors, "    ")
    )
}
