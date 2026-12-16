use std::path::{Path, PathBuf};

include!(concat!(env!("OUT_DIR"), "/glyphs.rs"));

const SHIPPED: &[(&str, &str)] = &[
    ("1password", "1password"),
    ("blender", "blender"),
    ("chromium", "chrome"),
    ("chromium-browser", "chrome"),
    ("chromium_chromium", "chrome"),
    ("claude-desktop", "claude"),
    ("claude-desktop-unofficial", "claude"),
    ("code", "vscode"),
    ("code-oss", "vscode"),
    ("code_code", "vscode"),
    ("codium", "vscode"),
    ("com.discordapp.Discord", "discord"),
    ("com.google.Chrome", "chrome"),
    ("com.mitchellh.ghostty", "ghostty"),
    ("com.obsproject.Studio", "obs"),
    ("com.onepassword.OnePassword", "1password"),
    ("com.spotify.Client", "spotify"),
    ("com.valvesoftware.Steam", "steam"),
    ("com.visualstudio.code", "vscode"),
    ("com.vscodium.codium", "vscode"),
    ("dev.vencord.Vesktop", "discord"),
    ("dev.zed.Zed", "zed"),
    ("discord", "discord"),
    ("firefox", "firefox"),
    ("firefox_firefox", "firefox"),
    ("gimp", "gimp"),
    ("google-chrome", "chrome"),
    ("helium", "helium"),
    ("io.github.Figma_Linux.figma_linux", "figma"),
    ("net.imput.helium", "helium"),
    ("net.thunderbird.Thunderbird", "thunderbird"),
    ("obs", "obs"),
    ("org.blender.Blender", "blender"),
    ("org.chromium.Chromium", "chrome"),
    ("org.gimp.GIMP", "gimp"),
    ("org.mozilla.firefox", "firefox"),
    ("org.mozilla.thunderbird", "thunderbird"),
    ("org.telegram.desktop", "telegram"),
    ("raffi", "raffi"),
    ("spotify", "spotify"),
    ("spotify_spotify", "spotify"),
    ("steam", "steam"),
    ("telegram-desktop", "telegram"),
    ("telegramdesktop", "telegram"),
    ("thunderbird", "thunderbird"),
    ("vesktop", "discord"),
    ("zed", "zed"),
];
const WEB_APPS: &[(&str, &str)] = &[("mccjnooclmfoaijmijbeelljlikjmmam", "figma")];
const BROWSERS: [&str; 5] = ["chrome", "chromium", "brave", "msedge", "helium"];
const WEB_APP_ID: usize = 32;
const GLYPH_FOLDERS: [&str; 2] = ["icons/hicolor/scalable/apps", "icons/hicolor/symbolic/apps"];

fn web_app(base: &str) -> Option<&'static str> {
    let (browser, rest) = base.split_once('-')?;
    let id = rest
        .get(..WEB_APP_ID)
        .filter(|_| rest.as_bytes().get(WEB_APP_ID) == Some(&b'-'))?;
    if !BROWSERS.contains(&browser) || !id.bytes().all(|letter| (b'a'..=b'p').contains(&letter)) {
        return None;
    }
    WEB_APPS
        .iter()
        .find(|(known, _)| *known == id)
        .map(|(_, glyph)| *glyph)
}

fn shipped(base: &str) -> Option<&'static str> {
    if base.contains('-')
        && let Some(glyph) = web_app(base)
    {
        return Some(glyph);
    }
    SHIPPED
        .iter()
        .find(|(known, _)| *known == base)
        .map(|(_, glyph)| *glyph)
}

pub(super) fn glyph_names(id: &str, icon: Option<&str>) -> Vec<String> {
    let themed = icon.filter(|icon| !Path::new(icon).is_absolute() && !icon.ends_with("-symbolic"));
    let bases: Vec<&str> = [Some(id), themed].into_iter().flatten().collect();
    let mut names: Vec<String> = bases
        .iter()
        .map(|base| format!("{base}-symbolic"))
        .collect();
    if let Some(glyph) = bases.iter().find_map(|base| shipped(base)) {
        names.push(format!("kestrel-{glyph}-symbolic"));
    }
    names.dedup();
    names
}

pub(super) fn symbolic(name: &str) -> Option<PathBuf> {
    let file = format!("{name}.svg");
    adler::data_folders()
        .iter()
        .flat_map(|folder| GLYPH_FOLDERS.map(|glyphs| folder.join(glyphs).join(&file)))
        .find(|path| path.exists())
        .or_else(|| adler::find_icon(name, None))
}
