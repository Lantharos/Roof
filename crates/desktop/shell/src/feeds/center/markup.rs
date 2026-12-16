pub(super) fn plain(markup: &str) -> String {
    let mut text = String::with_capacity(markup.len());
    let mut rest = markup;
    while let Some(start) = rest.find(['<', '&']) {
        text.push_str(&rest[..start]);
        rest = &rest[start..];
        if rest.starts_with('<') {
            let Some(end) = rest.find('>') else {
                text.push_str(rest);
                return text;
            };
            rest = &rest[end + 1..];
        } else {
            let (character, length) = entity(rest);
            text.push_str(character);
            rest = &rest[length..];
        }
    }
    text.push_str(rest);
    text
}

fn entity(text: &str) -> (&str, usize) {
    const ENTITIES: [(&str, &str); 5] = [
        ("&amp;", "&"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&apos;", "'"),
    ];
    ENTITIES
        .iter()
        .find(|(name, _)| text.starts_with(name))
        .map_or(("&", 1), |(name, character)| (*character, name.len()))
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn strips_tags_and_decodes_entities() {
        assert_eq!(plain("<b>Tom</b> &amp; <i>Jerry</i>"), "Tom & Jerry");
        assert_eq!(plain("5 &lt; 6 & 7"), "5 < 6 & 7");
        assert_eq!(plain("<a href=\"x\">link</a>"), "link");
    }
}
