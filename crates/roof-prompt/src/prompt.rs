use std::env;
use std::io::{BufRead, Write};
use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use serde_json::{Value, json};

use crate::pick::Screenshot;

const DISPLAYS: u32 = 1;
const WINDOWS: u32 = 2;

pub(crate) struct Prompt {
    kind: String,
    picture: String,
    shown: Option<String>,
    lists_windows: bool,
    screenshot: Option<Screenshot>,
    loupe: Option<String>,
}

impl Prompt {
    pub(crate) fn from_args() -> Option<(Self, Vec<Box<dyn Feed>>)> {
        let mut args = env::args().skip(1);
        let mut screenshot = None;
        let mut companions = Vec::new();
        let shown = match args.next()?.as_str() {
            "pick" => {
                let path = args.next()?;
                screenshot = Some(Screenshot::load(&path, &args.next()?)?);
                json!({ "kind": "pick" })
            }
            "shortcuts" => json!({
                "kind": "shortcuts",
                "appId": args.next().unwrap_or_default(),
                "title": args.next().unwrap_or_default(),
            }),
            "access" => {
                let mut next = || args.next().unwrap_or_default();
                json!({
                    "kind": "access",
                    "appId": next(),
                    "title": next(),
                    "subtitle": next(),
                    "body": next(),
                    "grant": next(),
                    "deny": next(),
                    "icon": next(),
                })
            }
            "dialog" => serde_json::from_str(&args.next()?).ok()?,
            "headset" => json!({ "kind": "headset", "choices": args.collect::<Vec<_>>() }),
            "capture" => {
                let purpose = args.next()?;
                let app_id = args.next().unwrap_or_default();
                let types: u32 = args.next()?.parse().ok()?;
                json!({
                    "kind": "capture",
                    "purpose": purpose,
                    "appId": app_id,
                    "displays": types & DISPLAYS != 0,
                    "windows": types & WINDOWS != 0,
                    "multiple": args.next().as_deref() == Some("multiple"),
                })
            }
            "keyring" => {
                let mut first = String::new();
                std::io::stdin().lock().read_line(&mut first).ok()?;
                let mut shown: Value = serde_json::from_str::<Value>(&first).ok()?["show"].take();
                shown["shown"] = shown["kind"].take();
                shown["kind"] = json!("keyring");
                shown
            }
            "polkit" => {
                let (shown, feeds) = crate::polkit::read()?;
                companions = feeds;
                shown
            }
            _ => return None,
        };
        let prompt = Self {
            kind: shown["kind"].as_str()?.to_owned(),
            picture: shown["picture"].as_str().unwrap_or_default().to_owned(),
            lists_windows: shown["windows"] == true,
            shown: Some(shown.to_string()),
            screenshot,
            loupe: None,
        };
        Some((prompt, companions))
    }

    pub(crate) fn kind(&self) -> &str {
        &self.kind
    }

    pub(crate) fn picture(&self) -> &str {
        &self.picture
    }

    pub(crate) fn lists_windows(&self) -> bool {
        self.lists_windows
    }
}

impl Feed for Prompt {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        let shown = self.shown.take().map(|json| Update {
            topic: "prompt",
            json,
        });
        let loupe = self.loupe.take().map(|json| Update {
            topic: "loupe",
            json,
        });
        shown.into_iter().chain(loupe).collect()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        let asked = || serde_json::from_str::<Value>(json).unwrap_or(Value::Null);
        match (topic, &self.screenshot) {
            ("look", Some(screenshot)) => {
                self.loupe = screenshot.look(&asked()).map(|loupe| loupe.to_string());
                self.loupe.is_some()
            }
            ("pick", Some(screenshot)) => {
                let picked = screenshot.pick(&asked()).unwrap_or(Value::Null);
                answer(&picked.to_string())
            }
            ("answer", _) => answer(json),
            ("say", _) => {
                say(json);
                false
            }
            _ => false,
        }
    }
}

fn say(json: &str) {
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{json}");
    let _ = stdout.flush();
}

fn answer(json: &str) -> ! {
    say(json);
    std::process::exit(0);
}
