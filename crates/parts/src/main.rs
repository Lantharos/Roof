//! The parts of Roof that carry a script engine, in one program installed
//! under each part's name, so the engine is on disk and in memory once.

use std::env;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    luft_dbus::panics::report();
    let program = env::current_exe()?;
    match program.file_name().and_then(|name| name.to_str()) {
        Some("shell") => shell::run(),
        Some("roof-extensions") => roof_extensions::run(),
        Some("keyboard") => keyboard::run(),
        Some("monument") => monument::run(),
        Some("prompt") => prompt::run(),
        _ => Err(format!("{} isn't a part of Roof", program.display()).into()),
    }
}
