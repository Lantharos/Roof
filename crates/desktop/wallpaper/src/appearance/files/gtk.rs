use tones::palette::{Colors, Scheme};

use super::blocks::{Block, Comment};

const LEGACY_NAMES: [(&str, &str); 13] = [
    ("theme_bg_color", "window-bg-color"),
    ("theme_fg_color", "window-fg-color"),
    ("theme_base_color", "view-bg-color"),
    ("theme_text_color", "view-fg-color"),
    ("theme_selected_bg_color", "accent-bg-color"),
    ("theme_selected_fg_color", "accent-fg-color"),
    ("theme_unfocused_bg_color", "window-bg-color"),
    ("theme_unfocused_fg_color", "window-fg-color"),
    ("theme_unfocused_base_color", "view-bg-color"),
    ("theme_unfocused_text_color", "view-fg-color"),
    ("theme_unfocused_selected_bg_color", "accent-bg-color"),
    ("theme_unfocused_selected_fg_color", "accent-fg-color"),
    ("borders", "border-color"),
];

const NOT_FLOATING: [&str; 8] = [
    "popup",
    "maximized",
    "fullscreen",
    "tiled",
    "tiled-top",
    "tiled-right",
    "tiled-bottom",
    "tiled-left",
];

fn named(colors: &Colors, dark: bool) -> [(&'static str, &str); 28] {
    let raised = if dark {
        "surfaceContainerHigh"
    } else {
        "surfaceContainerLowest"
    };
    [
        ("accent-bg-color", "primary"),
        ("accent-fg-color", "onPrimary"),
        ("accent-color", "primary"),
        ("destructive-bg-color", "error"),
        ("destructive-fg-color", "onError"),
        ("destructive-color", "error"),
        ("error-bg-color", "error"),
        ("error-fg-color", "onError"),
        ("error-color", "error"),
        ("window-bg-color", "surface"),
        ("window-fg-color", "onSurface"),
        ("view-bg-color", "surfaceContainerLowest"),
        ("view-fg-color", "onSurface"),
        ("headerbar-bg-color", "surfaceContainer"),
        ("headerbar-fg-color", "onSurface"),
        ("headerbar-backdrop-color", "surface"),
        ("sidebar-bg-color", "surfaceContainerLow"),
        ("sidebar-fg-color", "onSurface"),
        ("sidebar-backdrop-color", "surface"),
        ("card-bg-color", raised),
        ("card-fg-color", "onSurface"),
        ("dialog-bg-color", raised),
        ("dialog-fg-color", "onSurface"),
        ("popover-bg-color", raised),
        ("popover-fg-color", "onSurface"),
        ("thumbnail-bg-color", raised),
        ("thumbnail-fg-color", "onSurface"),
        ("border-color", "outlineVariant"),
    ]
    .map(|(name, role)| (name, colors[role].as_str()))
}

fn variables(colors: &Colors, dark: bool, indent: &str) -> String {
    named(colors, dark)
        .map(|(name, value)| format!("{indent}--{name}: {value};\n"))
        .concat()
}

fn colors_4(light: &Scheme, dark: &Scheme) -> String {
    format!(
        ":root {{\n{}}}\n@media (prefers-color-scheme: dark) {{\n  :root {{\n{}  }}\n}}\n",
        variables(&light.colors, false, "  "),
        variables(&dark.colors, true, "    ")
    )
}

fn colors_3(colors: &Colors, dark: bool) -> String {
    let named = named(colors, dark);
    let modern = named.map(|(name, value)| (name.replace('-', "_"), value));
    let legacy = LEGACY_NAMES.iter().filter_map(|(name, source)| {
        let (_, value) = named.iter().find(|(name, _)| name == source)?;
        Some(((*name).to_owned(), *value))
    });
    modern
        .into_iter()
        .chain(legacy)
        .map(|(name, value)| format!("@define-color {name} {value};\n"))
        .collect()
}

fn floating() -> String {
    let states = NOT_FLOATING.map(|state| format!(":not(.{state})"));
    format!("window.csd{}", states.concat())
}

fn edges_4() -> String {
    let window = floating();
    format!(
        "{window} {{ outline: none; box-shadow: 0 0 14px 5px rgba(0, 0, 0, 0.15), 0 0 5px 2px rgba(0, 0, 0, 0.1); }}
{window}:backdrop {{ box-shadow: 0 0 14px 5px transparent, 0 0 10px 5px rgba(0, 0, 0, 0.08); }}
"
    )
}

fn edges_3() -> String {
    let window = floating();
    format!(
        "headerbar, headerbar:backdrop, .titlebar:not(headerbar), .titlebar:backdrop:not(headerbar) {{ box-shadow: none; }}
{window} decoration {{ box-shadow: 0 3px 9px 1px rgba(0, 0, 0, 0.5); }}
{window} decoration:backdrop {{ box-shadow: 0 3px 9px 1px transparent, 0 2px 6px 2px rgba(0, 0, 0, 0.2); }}
messagedialog.csd decoration {{ box-shadow: 0 1px 2px rgba(0, 0, 0, 0.2); }}
"
    )
}

fn blocks(edges: String, colors: Option<String>) -> [Block; 2] {
    [
        Block {
            name: "Roof window edges",
            comment: Comment::Css,
            contents: Some(edges),
        },
        Block {
            name: "Roof wallpaper colors",
            comment: Comment::Css,
            contents: colors,
        },
    ]
}

pub(super) fn version_4(schemes: Option<(&Scheme, &Scheme)>) -> [Block; 2] {
    blocks(
        edges_4(),
        schemes.map(|(light, dark)| colors_4(light, dark)),
    )
}

pub(super) fn version_3(current: Option<(&Scheme, bool)>) -> [Block; 2] {
    blocks(
        edges_3(),
        current.map(|(scheme, dark)| colors_3(&scheme.colors, dark)),
    )
}
