include!(concat!(env!("OUT_DIR"), "/layouts.rs"));

const EMOJI: &str = include_str!("../emoji.json");
const FALLBACK: &str = "us";

pub(crate) fn emoji() -> &'static str {
    EMOJI
}

pub(crate) fn levels(group: &str, purpose: &str) -> &'static str {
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
