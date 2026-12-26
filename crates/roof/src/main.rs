mod input_methods;
mod part;

use std::env;
use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::path::Path;
use std::time::Instant;

use input_methods::InputMethods;
use part::Part;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;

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
const FOREGROUND_FAILURES_ALLOWED: u32 = 3;

fn main() -> io::Result<()> {
    luft_dbus::panics::report();
    let here = env::current_exe()?
        .parent()
        .expect("an executable lives in a folder")
        .to_owned();
    match env::args().nth(1).as_deref() {
        Some(GREETER) => foreground(vec![Part::finishing(here.join(LOGIN_SCREEN), &[GREETER])]),
        Some("--setup") => foreground(
            [Part::finishing("setup".into(), &[])]
                .into_iter()
                .chain(
                    ["wallpaper", "keyboard", "guard"].map(|part| Part::lasting(here.join(part))),
                )
                .collect(),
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
        .map(|part| Part::lasting(here.join(part)))
        .collect();
    let input_methods = InputMethods::follow()?;
    loop {
        input_methods.update(&mut parts);
        supervise(&mut parts, Some(input_methods.as_fd()))?;
    }
}

fn foreground(mut parts: Vec<Part>) -> io::Result<()> {
    loop {
        supervise(&mut parts, None)?;
        if parts[0].finished() {
            return Ok(());
        }
        if parts[0].failures() > FOREGROUND_FAILURES_ALLOWED {
            return Err(io::Error::other(
                "The foreground application stopped unexpectedly",
            ));
        }
    }
}

fn supervise(parts: &mut [Part], changes: Option<BorrowedFd<'_>>) -> io::Result<()> {
    let now = Instant::now();
    for part in &mut *parts {
        if part.due().is_some_and(|due| due <= now) {
            part.start();
        }
    }
    let mut events: Vec<PollFd> = parts
        .iter()
        .filter_map(Part::exited)
        .chain(changes)
        .map(|event| PollFd::from_borrowed_fd(event, PollFlags::IN))
        .collect();
    let wait = parts
        .iter()
        .filter_map(Part::due)
        .min()
        .map(|due| due.saturating_duration_since(Instant::now()))
        .map(|wait| Timespec::try_from(wait).expect("parts are due within seconds"));
    match poll(&mut events, wait.as_ref()) {
        Ok(_) | Err(Errno::INTR) => {}
        Err(error) => return Err(error.into()),
    }
    parts.iter_mut().try_for_each(Part::reap)
}
