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
    "tandem",
];
const LOGIN_SCREEN: &str = "monument";
const GREETER: &str = "--greeter";

fn main() -> io::Result<()> {
    luft_dbus::panics::report();
    let here = env::current_exe()?
        .parent()
        .expect("an executable lives in a folder")
        .to_owned();
    match env::args().nth(1).as_deref() {
        Some(GREETER) => foreground(
            Part::start(here.join(LOGIN_SCREEN), &[GREETER])?,
            Vec::new(),
        ),
        Some("--setup") => foreground(
            Part::start("setup".into(), &[])?,
            vec![
                Part::start(here.join("wallpaper"), &[])?,
                Part::start(here.join("keyboard"), &[])?,
                Part::start(here.join("guard"), &[])?,
            ],
        ),
        _ => desktop(&here),
    }
}

fn desktop(here: &Path) -> io::Result<()> {
    let programs: &[&str] = if env::var_os("KESTREL_KIOSK").is_some() {
        &["guard", "keyboard"]
    } else {
        &DESKTOP
    };
    let mut parts: Vec<Part> = programs
        .iter()
        .map(|part| Part::start(here.join(part), &[]))
        .chain([Part::start("ibus".into(), &["start", "--type", "wayland"])])
        .collect::<io::Result<_>>()?;
    while !parts.is_empty() {
        let Some((index, finished)) = next_stopped(&mut parts)? else {
            continue;
        };
        let ended = finished && parts[index].may_finish();
        if ended || !parts[index].restart() {
            parts.swap_remove(index);
        }
    }
    Ok(())
}

fn foreground(app: Part, mut parts: Vec<Part>) -> io::Result<()> {
    parts.insert(0, app);
    loop {
        let Some((index, finished)) = next_stopped(&mut parts)? else {
            continue;
        };
        let ended = finished && index == 0;
        if !ended && parts[index].restart() {
            continue;
        }
        parts.swap_remove(index);
        if index == 0 {
            parts.iter_mut().for_each(Part::stop);
            return if finished {
                Ok(())
            } else {
                Err(io::Error::other(
                    "The foreground application stopped unexpectedly",
                ))
            };
        }
    }
}

fn next_stopped(parts: &mut [Part]) -> io::Result<Option<(usize, bool)>> {
    let waited = loop {
        match wait(WaitOptions::empty()) {
            Err(rustix::io::Errno::INTR) => continue,
            result => break result?,
        }
    };
    let Some((pid, status)) = waited else {
        return Ok(None);
    };
    Ok(parts
        .iter()
        .position(|part| part.pid() == Some(pid))
        .map(|index| {
            parts[index].exited();
            (index, status.exit_status() == Some(0))
        }))
}
