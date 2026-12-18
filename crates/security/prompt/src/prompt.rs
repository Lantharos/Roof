use std::env;
use std::io::Write;
use std::os::fd::{AsFd, BorrowedFd};

use adler::{Feed, Update};
use serde_json::{Value, json};

use crate::pick::Screenshot;

pub(crate) fn read_line() -> Option<String> {
    let stdin = std::io::stdin();
    let mut bytes = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        match rustix::io::read(stdin.as_fd(), &mut byte) {
            Ok(0) => break,
            Ok(_) => {
                bytes.push(byte[0]);
                if byte[0] == b'\n' {
                    break;
                }
            }
            Err(rustix::io::Errno::INTR) => {}
            Err(_) => return None,
        }
    }
    (!bytes.is_empty()).then(|| String::from_utf8(bytes).ok())?
}

pub(crate) struct Prompt {
    kind: String,
    picture: String,
    shown: Option<String>,
    lists_windows: bool,
    screenshot: Option<Screenshot>,
    loupe: Option<String>,
    cleanup: Option<Box<dyn FnOnce()>>,
}

impl Prompt {
    pub(crate) fn from_args() -> Option<(Self, Vec<Box<dyn Feed>>)> {
        let mut args = env::args().skip(1);
        let mut screenshot = None;
        let mut companions = Vec::new();
        let mut cleanup = None;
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
            "dialog" | "credentials" | "mount" => serde_json::from_str(&read_line()?).ok()?,
            "headset" => json!({ "kind": "headset", "choices": args.collect::<Vec<_>>() }),
            "review" => {
                let mut review: Value = serde_json::from_str(&read_line()?).ok()?;
                let pid = u32::try_from(review["pid"].as_u64()?).ok()?;
                review["launchers"] = json!(crate::polkit::subject::parents(pid));
                review
            }
            "keyring" => {
                let mut shown: Value =
                    serde_json::from_str::<Value>(&read_line()?).ok()?["show"].take();
                shown["shown"] = shown["kind"].take();
                shown["kind"] = json!("keyring");
                shown
            }
            "polkit" => {
                let polkit = crate::polkit::read()?;
                companions = polkit.feeds;
                cleanup = Some(polkit.stop);
                polkit.shown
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
            cleanup,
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
                self.answer(&picked.to_string())
            }
            ("answer", _) => self.answer(json),
            ("say", _) => {
                say(json);
                false
            }
            _ => false,
        }
    }
}

impl Prompt {
    fn answer(&mut self, json: &str) -> ! {
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
        say(json);
        std::process::exit(0);
    }
}

fn say(json: &str) {
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "{json}");
    let _ = stdout.flush();
}
