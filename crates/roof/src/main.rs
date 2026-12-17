mod part;

use std::env;
use std::io;
use std::path::Path;

use part::Part;
use rustix::process::{WaitOptions, wait};

const DESKTOP: [&str; 9] = [
    "wallpaper",
    "shell",
    "roof-extensions",
    "keyboard",
    "guard",
    "notices",
    "daylight",
    "screencast",
    "peek",
];
const LOGIN_SCREEN: &str = "monument";
const GREETER: &str = "--greeter";

fn main() -> io::Result<()> {
    let here = env::current_exe()?
        .parent()
        .expect("an executable lives in a folder")
        .to_owned();
    if env::args().nth(1).as_deref() == Some(GREETER) {
        login_screen(&here)
    } else {
        desktop(&here)
    }
}

fn desktop(here: &Path) -> io::Result<()> {
    let mut parts: Vec<Part> = DESKTOP
        .iter()
        .map(|part| Part::start(here.join(part), &[]))
        .chain([Part::start("ibus".into(), &["start", "--type", "wayland"])])
        .collect::<io::Result<_>>()?;
    while !parts.is_empty() {
        let Some((index, finished)) = next_stopped(&parts)? else {
            continue;
        };
        if finished || !parts[index].restart()? {
            parts.swap_remove(index);
        }
    }
    Ok(())
}

/// The login screen with the on-screen keyboard beside it, until someone
/// signs in and the login screen ends.
fn login_screen(here: &Path) -> io::Result<()> {
    let login_screen = here.join(LOGIN_SCREEN);
    let mut parts = vec![
        Part::start(login_screen.clone(), &[GREETER])?,
        Part::start(here.join("keyboard"), &[])?,
    ];
    loop {
        let Some((index, finished)) = next_stopped(&parts)? else {
            continue;
        };
        let ended = parts[index].runs(&login_screen) && finished;
        if finished || !parts[index].restart()? {
            parts.swap_remove(index);
        }
        if ended || !parts.iter().any(|part| part.runs(&login_screen)) {
            parts.iter_mut().for_each(Part::stop);
            return Ok(());
        }
    }
}

fn next_stopped(parts: &[Part]) -> io::Result<Option<(usize, bool)>> {
    let Some((pid, status)) = wait(WaitOptions::empty())? else {
        return Ok(None);
    };
    Ok(parts
        .iter()
        .position(|part| part.pid() == pid)
        .map(|index| (index, status.exit_status() == Some(0))))
}
