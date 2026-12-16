mod part;

use std::env;
use std::io;

use part::Part;
use rustix::process::{WaitOptions, wait};

const PARTS: [&str; 8] = [
    "roof-wallpaper",
    "roof-taskbar",
    "roof-keyboard",
    "roof-switcher",
    "roof-osd",
    "roof-windows",
    "roof-guard",
    "roof-system",
];

fn main() -> io::Result<()> {
    let here = env::current_exe()?
        .parent()
        .expect("an executable lives in a folder")
        .to_owned();
    let mut parts: Vec<Part> = PARTS
        .iter()
        .map(|part| Part::start(here.join(part), &[]))
        .chain([Part::start("ibus".into(), &["start", "--type", "wayland"])])
        .collect::<io::Result<_>>()?;
    while !parts.is_empty() {
        let Some((pid, status)) = wait(WaitOptions::empty())? else {
            continue;
        };
        let Some(index) = parts.iter().position(|part| part.pid() == pid) else {
            continue;
        };
        if status.exit_status() == Some(0) || !parts[index].restart()? {
            parts.swap_remove(index);
        }
    }
    Ok(())
}
