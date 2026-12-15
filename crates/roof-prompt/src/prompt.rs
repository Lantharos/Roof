use std::env;
use std::io::Write;
use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use serde_json::json;

pub(crate) struct Prompt {
    shown: Option<String>,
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
            _ => return None,
        };
        Some(Self {
            shown: Some(shown.to_string()),
        })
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
