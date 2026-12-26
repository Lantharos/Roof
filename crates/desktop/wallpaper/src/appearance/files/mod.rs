mod blocks;
mod exports;
mod ghostty;
mod gtk;
mod qt;

use std::env;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use blocks::{keep, keep_blocks};
use tones::palette::Scheme;

const SETTLE: Duration = Duration::from_millis(400);

/// The colours as they're written for programs that don't ask Roof.
#[derive(Clone, PartialEq)]
pub(super) struct Look {
    pub(super) accent: String,
    pub(super) accent_name: &'static str,
    pub(super) dark: bool,
    pub(super) pure_black: bool,
    pub(super) light_scheme: Scheme,
    pub(super) dark_scheme: Scheme,
    pub(super) theme_apps: bool,
}

impl Look {
    fn current(&self) -> &Scheme {
        if self.dark {
            &self.dark_scheme
        } else {
            &self.light_scheme
        }
    }
}

pub(super) struct Files {
    looks: Sender<Look>,
    latest: Option<Look>,
}

impl Files {
    pub(super) fn follow() -> io::Result<Self> {
        let (looks, received) = mpsc::channel();
        thread::Builder::new()
            .name("roof-app-colours".into())
            .spawn(move || write_settled(&received))?;
        Ok(Self {
            looks,
            latest: None,
        })
    }

    pub(super) fn show(&mut self, look: Look) {
        if self.latest.as_ref() == Some(&look) {
            return;
        }
        self.latest = Some(look.clone());
        let _ = self.looks.send(look);
    }
}

fn write_settled(looks: &Receiver<Look>) {
    let config = folder("XDG_CONFIG_HOME", ".config");
    let data = folder("XDG_DATA_HOME", ".local/share");
    while let Ok(mut look) = looks.recv() {
        while let Ok(newer) = looks.recv_timeout(SETTLE) {
            look = newer;
        }
        write(&look, &config, &data);
    }
}

fn folder(variable: &str, below_home: &str) -> PathBuf {
    env::var_os(variable)
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(below_home)))
        .unwrap_or_default()
}

fn write(look: &Look, config: &Path, data: &Path) {
    let themed = look.theme_apps.then_some(look.current());
    let schemes = look
        .theme_apps
        .then_some((&look.light_scheme, &look.dark_scheme));
    let ghostty = config.join(ghostty::PROGRAM);
    let kept = [
        keep(
            &config.join("kestrel/appearance.json"),
            Some(&exports::json(look)),
        ),
        keep(
            &config.join("kestrel/appearance.css"),
            Some(&exports::css(look)),
        ),
        keep_blocks(&config.join("gtk-4.0/gtk.css"), &gtk::version_4(schemes)),
        keep_blocks(
            &config.join("gtk-3.0/gtk.css"),
            &gtk::version_3(themed.map(|scheme| (scheme, look.dark))),
        ),
        keep(
            &config.join(format!("qt6ct/colors/{}.conf", qt::NAME)),
            themed.map(|scheme| qt::palette(&scheme.colors)).as_deref(),
        ),
        keep(
            &data.join(format!("color-schemes/{}.colors", qt::NAME)),
            themed
                .map(|scheme| qt::kde_scheme(&scheme.colors))
                .as_deref(),
        ),
        match schemes {
            Some((light, dark)) => ghostty::apply(&ghostty, light, dark),
            None => ghostty::remove(&ghostty),
        },
    ];
    for error in kept.into_iter().filter_map(Result::err) {
        eprintln!("wallpaper: the colours for other apps weren't saved: {error}");
    }
}
