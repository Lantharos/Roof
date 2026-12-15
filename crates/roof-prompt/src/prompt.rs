use std::env;
use std::io::Write;
use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use serde_json::json;

const DISPLAYS: u32 = 1;
const WINDOWS: u32 = 2;

pub(crate) struct Prompt {
    shown: Option<String>,
    lists_windows: bool,
}

impl Prompt {
    pub(crate) fn from_args() -> Option<Self> {
        let mut args = env::args().skip(1);
        let shown = match args.next()?.as_str() {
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
            "capture" => {
                let purpose = args.next()?;
                let app_id = args.next().unwrap_or_default();
                let types: u32 = args.next()?.parse().ok()?;
                json!({
                    "kind": "capture",
                    "screenshot": purpose == "screenshot",
                    "appId": app_id,
                    "displays": types & DISPLAYS != 0,
                    "windows": types & WINDOWS != 0,
                    "multiple": args.next().as_deref() == Some("multiple"),
                })
            }
            _ => return None,
        };
        Some(Self {
            lists_windows: shown["windows"] == true,
            shown: Some(shown.to_string()),
        })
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
        self.shown
            .take()
            .map(|json| Update {
                topic: "prompt",
                json,
            })
            .into_iter()
            .collect()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "answer" {
            return false;
        }
        let mut stdout = std::io::stdout().lock();
        let _ = writeln!(stdout, "{json}");
        let _ = stdout.flush();
        std::process::exit(0);
    }
}
