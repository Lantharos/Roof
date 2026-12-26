use adler::{Feed, Update};
use serde::Deserialize;

include!(concat!(env!("OUT_DIR"), "/layouts.rs"));

const EMOJI: &str = include_str!("../emoji.json");
const FALLBACK: &str = "us";

fn levels(group: &str, purpose: &str) -> &'static str {
    if let Some(fixed) = named(purpose) {
        return fixed;
    }
    let extended = purpose == "terminal";
    candidates(group)
        .into_iter()
        .map(|name| {
            if extended {
                format!("{name}-extended")
            } else {
                name
            }
        })
        .find_map(|name| named(&name))
        .or_else(|| named(FALLBACK))
        .expect("the fallback layout is built in")
}

fn candidates(group: &str) -> Vec<String> {
    match group.split_once('+') {
        None => vec![group.to_owned(), FALLBACK.to_owned()],
        Some((layout, variant)) if variant.starts_with("latin") => {
            let latin = if layout == "rs" { "hr" } else { FALLBACK };
            vec![group.to_owned(), latin.to_owned(), FALLBACK.to_owned()]
        }
        Some((layout, _)) => vec![group.to_owned(), layout.to_owned(), FALLBACK.to_owned()],
    }
}

#[derive(Deserialize)]
struct Layout {
    group: String,
    purpose: String,
}

#[derive(Default)]
pub struct Layouts(Vec<Update>);

impl Feed for Layouts {
    fn fd(&self) -> Option<std::os::fd::BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        std::mem::take(&mut self.0)
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        match topic {
            "layout" => {
                let Ok(layout) = serde_json::from_str::<Layout>(json) else {
                    return false;
                };
                self.0.push(Update {
                    topic: "levels",
                    json: levels(&layout.group, &layout.purpose).to_owned(),
                });
            }
            "emoji" => self.0.push(Update {
                topic: "emoji",
                json: EMOJI.to_owned(),
            }),
            _ => return false,
        }
        true
    }
}
