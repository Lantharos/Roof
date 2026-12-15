use std::collections::HashMap;
use std::fs;
use std::sync::OnceLock;

use roxmltree::{Document, Node, ParsingOptions};

const RULES: [&str; 2] = [
    "/usr/share/X11/xkb/rules/evdev.xml",
    "/usr/share/X11/xkb/rules/evdev.extras.xml",
];
const SUBSCRIPT_ONE: u32 = 0x2081;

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

pub(crate) fn named(layouts: &[String]) -> Vec<LayoutName> {
    let registry = registry();
    let mut named: Vec<LayoutName> = layouts
        .iter()
        .map(|layout| {
            let (name, short) = registry.get(layout).map_or_else(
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
        .collect();
    let shorts: Vec<String> = named.iter().map(|layout| layout.short.clone()).collect();
    for (index, layout) in named.iter_mut().enumerate() {
        let same: Vec<usize> = (0..shorts.len())
            .filter(|&other| shorts[other] == shorts[index])
            .collect();
        if same.len() > 1 {
            let position = same.iter().position(|&other| other == index).unwrap_or(0) as u32;
            layout
                .short
                .extend(char::from_u32(SUBSCRIPT_ONE + position));
        }
    }
    named
}

fn registry() -> &'static HashMap<String, Described> {
    static REGISTRY: OnceLock<HashMap<String, Described>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut registry = HashMap::new();
        for path in RULES {
            if let Ok(text) = fs::read_to_string(path)
                && let Ok(document) = Document::parse_with_options(
                    &text,
                    ParsingOptions {
                        allow_dtd: true,
                        ..ParsingOptions::default()
                    },
                )
            {
                read(&document, &mut registry);
            }
        }
        registry
    })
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
