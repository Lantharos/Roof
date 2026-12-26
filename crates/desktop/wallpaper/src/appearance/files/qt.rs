use tones::color::from_hex;
use tones::palette::Colors;

pub(super) const NAME: &str = "Roof";

fn roles(colors: &Colors, disabled: bool) -> String {
    let color = |role: &str| colors[role].as_str();
    let text = color(if disabled { "outline" } else { "onSurface" });
    [
        text,
        color("surfaceContainerHigh"),
        color("surfaceContainerHighest"),
        color("surfaceContainerHigh"),
        color("surfaceContainerLowest"),
        color("outlineVariant"),
        text,
        color("inverseOnSurface"),
        text,
        color("surfaceContainerLowest"),
        color("surface"),
        "#000000",
        color("primary"),
        color("onPrimary"),
        color("primary"),
        color("tertiary"),
        color("surfaceContainerLow"),
        color("surface"),
        color("inverseSurface"),
        color("inverseOnSurface"),
        color("onSurfaceVariant"),
        color("primary"),
    ]
    .join(", ")
}

pub(super) fn palette(colors: &Colors) -> String {
    let active = roles(colors, false);
    let disabled = roles(colors, true);
    format!(
        "[ColorScheme]\nactive_colors={active}\ninactive_colors={active}\ndisabled_colors={disabled}\n"
    )
}

struct Group {
    name: &'static str,
    background: &'static str,
    alternate: &'static str,
    foreground: &'static str,
    inactive: &'static str,
    accent: &'static str,
}

impl Group {
    const fn plain(name: &'static str, background: &'static str, alternate: &'static str) -> Self {
        Self {
            name,
            background,
            alternate,
            foreground: "onSurface",
            inactive: "onSurfaceVariant",
            accent: "primary",
        }
    }

    fn text(&self, rgb: impl Fn(&str) -> String) -> String {
        let entries = [
            ("BackgroundNormal", self.background),
            ("BackgroundAlternate", self.alternate),
            ("ForegroundNormal", self.foreground),
            ("ForegroundInactive", self.inactive),
            ("ForegroundActive", self.accent),
            ("ForegroundLink", self.accent),
            ("ForegroundVisited", "tertiary"),
            ("ForegroundNegative", "error"),
            ("DecorationFocus", "primary"),
            ("DecorationHover", "primary"),
        ];
        let entries = entries.map(|(key, role)| format!("{key}={}\n", rgb(role)));
        format!("[Colors:{}]\n{}\n", self.name, entries.concat())
    }
}

const GROUPS: [Group; 6] = [
    Group::plain("Window", "surface", "surfaceContainerLow"),
    Group::plain("View", "surfaceContainerLowest", "surfaceContainerLow"),
    Group::plain("Button", "surfaceContainerHigh", "surfaceContainerHighest"),
    Group::plain("Header", "surfaceContainer", "surface"),
    Group {
        name: "Selection",
        background: "primary",
        alternate: "primaryContainer",
        foreground: "onPrimary",
        inactive: "onPrimary",
        accent: "onPrimary",
    },
    Group {
        name: "Tooltip",
        background: "inverseSurface",
        alternate: "inverseSurface",
        foreground: "inverseOnSurface",
        inactive: "inverseOnSurface",
        accent: "inversePrimary",
    },
];

pub(super) fn kde_scheme(colors: &Colors) -> String {
    let rgb = |role: &str| {
        let [red, green, blue] = from_hex(&colors[role]).expect("the palette holds hex colours");
        format!("{red},{green},{blue}")
    };
    let groups = GROUPS.each_ref().map(|group| group.text(rgb)).concat();
    format!(
        "{groups}[General]\nColorScheme={NAME}\nName={NAME}\n\n[WM]\nactiveBackground={}\nactiveForeground={}\ninactiveBackground={}\ninactiveForeground={}\n",
        rgb("surfaceContainer"),
        rgb("onSurface"),
        rgb("surface"),
        rgb("onSurfaceVariant"),
    )
}
