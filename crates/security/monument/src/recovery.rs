use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use luft_recovery_key::{self as recovery, LONGEST_WORD, SHORTEST_PREFIX, WORDS};
use serde_json::{Value, json};

#[derive(Default)]
pub(crate) struct Recovery {
    words: [[u8; LONGEST_WORD + 1]; WORDS],
    current: usize,
    submit: bool,
}

impl Drop for Recovery {
    fn drop(&mut self) {
        auth::forget(self.words.as_flattened_mut());
    }
}

impl Recovery {
    fn token(&self, index: usize) -> &[u8] {
        let bytes = &self.words[index];
        &bytes[..bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len())]
    }

    fn advance(&mut self) {
        if !self.token(self.current).is_empty() && self.current + 1 < WORDS {
            self.current += 1;
        }
    }

    fn insert(&mut self, text: &str) {
        for byte in text.bytes() {
            if byte.is_ascii_whitespace() {
                self.advance();
            } else if byte.is_ascii_alphabetic() {
                let size = self.token(self.current).len();
                if size <= LONGEST_WORD {
                    self.words[self.current][size] = byte.to_ascii_lowercase();
                }
            }
        }
    }

    fn erase(&mut self) {
        let size = self.token(self.current).len();
        if size == 0 {
            self.current = self.current.saturating_sub(1);
        } else {
            self.words[self.current][size - 1] = 0;
        }
    }

    fn report(&self) -> Value {
        let mut completed = [""; WORDS];
        let mut unknown = None;
        let mut count = 0;
        let slots: Vec<_> = completed
            .iter_mut()
            .enumerate()
            .map(|(index, full)| {
                let token = self.token(index);
                let typed = std::str::from_utf8(token).expect("ASCII letters");
                let active = index == self.current;
                count += usize::from(!typed.is_empty());
                let word = recovery::word(token);
                let invalid = word.is_none()
                    && !typed.is_empty()
                    && (!active || typed.len() >= SHORTEST_PREFIX || self.submit);
                if invalid {
                    unknown.get_or_insert(index + 1);
                }
                *full = word.unwrap_or_default();
                let shown = if active { typed } else { word.unwrap_or(typed) };
                let rest = word.and_then(|w| w.strip_prefix(shown)).unwrap_or_default();
                json!({ "shown": shown, "rest": rest, "invalid": invalid })
            })
            .collect();
        let complete = completed.iter().all(|word| !word.is_empty());
        let valid = complete.then(|| recovery::checks(&completed));
        let answer = (self.submit && valid == Some(true)).then(|| completed.join(" "));
        json!({ "slots": slots, "current": self.current, "unknown": unknown, "count": count,
            "valid": valid, "submitted": self.submit, "answer": answer })
    }
}

impl Feed for Recovery {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        let report = self.report();
        if report["answer"].is_string() {
            *self = Self::default();
        }
        vec![Update {
            topic: "recovery",
            json: report.to_string(),
        }]
    }

    fn receive(&mut self, topic: &str, input: &str) -> bool {
        if topic != "recovery" {
            return false;
        }
        let Ok(request) = serde_json::from_str::<Value>(input) else {
            return false;
        };
        self.submit = false;
        match request.as_str() {
            Some("clear") => *self = Self::default(),
            Some("erase") => self.erase(),
            Some("submit") => self.submit = true,
            Some("next") => self.advance(),
            Some("previous") => self.current = self.current.saturating_sub(1),
            None if let Some(index) = request["select"].as_u64().filter(|&i| i < WORDS as u64) => {
                self.current = index as usize;
            }
            None if let Some(text) = request["insert"].as_str() => self.insert(text),
            _ => return false,
        }
        true
    }
}
