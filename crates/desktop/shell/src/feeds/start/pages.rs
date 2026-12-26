use std::fs;

const FOLDER: &str = "luft/settings-pages";
const FALLBACK: &str = "en";

/// The pages of Settings in `language`, from the list it installs.
pub(super) fn read(language: &str) -> Option<String> {
    [language, FALLBACK].iter().find_map(|name| {
        glib::system_data_dirs()
            .iter()
            .find_map(|dir| fs::read_to_string(dir.join(FOLDER).join(format!("{name}.json"))).ok())
    })
}
