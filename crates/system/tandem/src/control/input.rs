use std::io::{self, BufRead, BufReader, IoSlice, Lines};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::process::{ChildStdout, Command, Stdio};
use std::thread;
use std::time::Duration;

use i18n::t;
use rustix::net::{SendAncillaryBuffer, SendAncillaryMessage, SendFlags, sendmsg};
use xkbcommon::xkb::Keysym;

use super::eis::Eis;
use super::keys::Combo;
use crate::L10N;
use crate::errors::{Answer, TandemError};

const KEYBOARD_AND_POINTER: u8 = 3;
const BUTTONS: [u32; 3] = [0x110, 0x112, 0x111];
const DRAG_STEPS: u32 = 12;
const DRAG_INTERVAL: Duration = Duration::from_millis(16);
const NOTCH: i32 = 120;

pub(crate) type Point = (f64, f64);

pub(crate) enum Action {
    Move(Point),
    Click { at: Point, button: u32, count: u32 },
    Drag { from: Point, to: Point, button: u32 },
    Scroll { at: Point, dx: i32, dy: i32 },
    Type(Vec<Keysym>),
    Press { combo: Combo, hold: Duration },
}

impl Action {
    pub(crate) fn points(&self) -> Vec<Point> {
        match self {
            Self::Move(at) | Self::Click { at, .. } | Self::Scroll { at, .. } => vec![*at],
            Self::Drag { from, to, .. } => vec![*from, *to],
            Self::Type(_) | Self::Press { .. } => Vec::new(),
        }
    }
}

enum Dropped {
    Held,
    Elsewhere,
}

/// Sends input to one window through a confined remote input session, so
/// none of it reaches anything else.
pub(crate) async fn send(identifier: String, missing: TandemError, action: Action) -> Answer<()> {
    let (done, result) = async_channel::bounded(1);
    thread::Builder::new()
        .name("tandem-input".into())
        .spawn(move || {
            let _ = done.send_blocking(run(&identifier, missing, &action));
        })?;
    result
        .recv()
        .await
        .expect("the input thread always answers")
}

fn run(identifier: &str, missing: TandemError, action: &Action) -> Answer<()> {
    let (control, theirs) = UnixStream::pair()?;
    let mut remote = Command::new(status::screencast::program())
        .args(["--window", identifier, "remote", "--confined"])
        .stdin(Stdio::from(OwnedFd::from(theirs)))
        .stdout(Stdio::piped())
        .spawn()?;
    let mut said = BufReader::new(remote.stdout.take().expect("stdout is piped")).lines();
    if !said
        .next()
        .is_some_and(|line| line.is_ok_and(|line| line == "ready"))
    {
        let _ = remote.wait();
        return Err(missing);
    }
    let sent = deliver(&control, &mut said, identifier, action);
    drop(control);
    let _ = remote.wait();
    match sent? {
        None => Ok(()),
        Some(Dropped::Held) => Err(TandemError::Busy(t!(L10N, "tandem-error-input-held"))),
        Some(Dropped::Elsewhere) => Err(TandemError::Busy(t!(L10N, "tandem-error-input-dropped"))),
    }
}

fn hand_over(control: &UnixStream, socket: Option<&UnixStream>) -> io::Result<()> {
    let fds = socket.map(|socket| [socket.as_fd()]);
    let mut space = [std::mem::MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
    let mut ancillary = SendAncillaryBuffer::new(&mut space);
    if let Some(fds) = &fds {
        ancillary.push(SendAncillaryMessage::ScmRights(fds));
    }
    sendmsg(
        control,
        &[IoSlice::new(&[KEYBOARD_AND_POINTER])],
        &mut ancillary,
        SendFlags::empty(),
    )?;
    Ok(())
}

fn deliver(
    control: &UnixStream,
    said: &mut Lines<BufReader<ChildStdout>>,
    identifier: &str,
    action: &Action,
) -> Answer<Option<Dropped>> {
    let (ours, eis) = UnixStream::pair()?;
    hand_over(control, Some(&eis))?;
    drop(eis);
    let mut eis = Eis::connect(ours, format!("window:{identifier}"))?;
    perform(&eis, action)?;
    eis.sync()?;
    hand_over(control, None)?;
    let mut dropped = None;
    for line in said {
        match line?.as_str() {
            "synced" => break,
            "dropped held" => dropped = Some(Dropped::Held),
            "dropped elsewhere" => dropped = dropped.or(Some(Dropped::Elsewhere)),
            _ => {}
        }
    }
    Ok(dropped)
}

fn button_code(button: u32) -> u32 {
    BUTTONS[button as usize - 1]
}

fn perform(eis: &Eis, action: &Action) -> Answer<()> {
    match action {
        Action::Move(at) => eis.move_to(*at),
        Action::Click { at, button, count } => {
            eis.move_to(*at);
            for _ in 0..*count {
                eis.button(button_code(*button), true);
                eis.button(button_code(*button), false);
            }
        }
        Action::Drag { from, to, button } => {
            eis.move_to(*from);
            eis.button(button_code(*button), true);
            for step in 1..=DRAG_STEPS {
                thread::sleep(DRAG_INTERVAL);
                let part = f64::from(step) / f64::from(DRAG_STEPS);
                eis.move_to((
                    from.0 + (to.0 - from.0) * part,
                    from.1 + (to.1 - from.1) * part,
                ));
            }
            thread::sleep(DRAG_INTERVAL);
            eis.button(button_code(*button), false);
        }
        Action::Scroll { at, dx, dy } => {
            eis.move_to(*at);
            for _ in 0..dy.unsigned_abs() {
                eis.scroll_step(0, dy.signum() * NOTCH);
            }
            for _ in 0..dx.unsigned_abs() {
                eis.scroll_step(dx.signum() * NOTCH, 0);
            }
        }
        Action::Type(keysyms) => {
            let presses = keysyms
                .iter()
                .map(|keysym| eis.keys().press(*keysym))
                .collect::<Answer<Vec<_>>>()?;
            for press in presses {
                eis.press(press, true);
                eis.press(press, false);
            }
        }
        Action::Press { combo, hold } => press_combo(eis, combo, *hold)?,
    }
    Ok(())
}

fn press_combo(eis: &Eis, combo: &Combo, hold: Duration) -> Answer<()> {
    let keys = eis.keys();
    let modifiers = combo
        .modifiers
        .iter()
        .map(|keysym| keys.press(*keysym))
        .collect::<Answer<Vec<_>>>()?;
    let mut pressed = combo
        .keys
        .iter()
        .map(|keysym| keys.press(*keysym))
        .collect::<Answer<Vec<_>>>()?;
    let holds_key = modifiers.is_empty();
    let held = if holds_key {
        pressed.split_off(pressed.len().saturating_sub(1))
    } else {
        modifiers
    };
    if !holds_key {
        held.iter().for_each(|press| eis.press(*press, true));
    }
    for press in &pressed {
        eis.press(*press, true);
        eis.press(*press, false);
    }
    if holds_key {
        held.iter().for_each(|press| eis.press(*press, true));
    }
    thread::sleep(hold);
    held.iter().rev().for_each(|press| eis.press(*press, false));
    Ok(())
}
