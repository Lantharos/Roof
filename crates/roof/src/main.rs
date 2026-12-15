use std::env;
use std::io;
use std::process::{Child, Command};

const SURFACES: [&str; 7] = [
    "roof-wallpaper",
    "roof-taskbar",
    "roof-keyboard",
    "roof-switcher",
    "roof-osd",
    "roof-windows",
    "roof-guard",
];

fn main() -> io::Result<()> {
    let here = env::current_exe()?
        .parent()
        .expect("an executable lives in a folder")
        .to_owned();
    let mut children: Vec<Child> = SURFACES
        .iter()
        .map(|surface| Command::new(here.join(surface)).spawn())
        .chain([input_methods()])
        .collect::<io::Result<_>>()?;
    for child in &mut children {
        child.wait()?;
    }
    Ok(())
}

fn input_methods() -> io::Result<Child> {
    Command::new("ibus")
        .args(["start", "--type", "wayland"])
        .spawn()
}
