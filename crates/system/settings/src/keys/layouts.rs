use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use roxmltree::{Document, Node, ParsingOptions};

use crate::stored::databases;

const RULES: [&str; 2] = [
    "/usr/share/X11/xkb/rules/evdev.xml",
    "/usr/share/X11/xkb/rules/evdev.extras.xml",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutName {
    pub layout: String,
    pub name: String,
    pub short: String,
}

struct Described {
    name: String,
    short: String,
}

/// Where the layouts a person made themselves are listed.
pub(crate) fn own_folder() -> Option<PathBuf> {
    Some(databases::config_folder()?.join("xkb/rules"))
}

pub(crate) fn named(layouts: &[String]) -> Vec<LayoutName> {
    let registry = registry();
    let mut own = HashMap::new();
    if layouts.iter().any(|layout| !registry.contains_key(layout))
        && let Some(folder) = own_folder()
    {
        add(&folder.join("evdev.xml"), &mut own);
    }
    layouts
        .iter()
        .map(|layout| {
            let (name, short) = registry
                .get(layout)
                .or_else(|| own.get(layout))
                .map_or_else(
                    || {
                        (
                            layout.clone(),
                            layout.split('+').next().unwrap_or(layout).to_owned(),
                        )
                    },
                    |described| (described.name.clone(), described.short.clone()),
                );
            LayoutName {
                layout: layout.clone(),
                name,
                short: short.to_uppercase(),
            }
        })
        .collect()
}

fn registry() -> &'static HashMap<String, Described> {
    static REGISTRY: OnceLock<HashMap<String, Described>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut registry = HashMap::new();
        for path in RULES {
            add(Path::new(path), &mut registry);
        }
        registry
    })
}

fn add(path: &Path, registry: &mut HashMap<String, Described>) {
    if let Ok(text) = fs::read_to_string(path)
        && let Ok(document) = Document::parse_with_options(
            &text,
            ParsingOptions {
                allow_dtd: true,
                ..ParsingOptions::default()
            },
        )
    {
        read(&document, registry);
    }
}

fn read(document: &Document, registry: &mut HashMap<String, Described>) {
    for layout in document
        .descendants()
        .filter(|node| node.has_tag_name("layout"))
    {
        let Some(item) = child(layout, "configItem") else {
            continue;
        };
        let Some(id) = text(item, "name") else {
            continue;
        };
        let short = text(item, "shortDescription").unwrap_or_else(|| id.clone());
        let name = text(item, "description").unwrap_or_else(|| id.clone());
        for variant in layout
            .descendants()
            .filter(|node| node.has_tag_name("variant"))
        {
            let Some(item) = child(variant, "configItem") else {
                continue;
            };
            let Some(variant_id) = text(item, "name") else {
                continue;
            };
            registry.insert(
                format!("{id}+{variant_id}"),
                Described {
                    name: text(item, "description").unwrap_or_else(|| name.clone()),
                    short: text(item, "shortDescription").unwrap_or_else(|| short.clone()),
                },
            );
        }
        registry.insert(id, Described { name, short });
    }
}

fn child<'a>(node: Node<'a, 'a>, tag: &str) -> Option<Node<'a, 'a>> {
    node.children().find(|child| child.has_tag_name(tag))
}

fn text(node: Node, tag: &str) -> Option<String> {
    child(node, tag)?.text().map(str::to_owned)
}
