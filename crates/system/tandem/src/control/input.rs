use std::io::{self, BufRead, BufReader, IoSlice, Lines, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::process::{Child, ChildStdout, Command, Stdio};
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
    Click {
        at: Point,
        button: u32,
        count: u32,
    },
    Drag {
        from: Point,
        to: Point,
        button: u32,
        modifiers: Vec<Keysym>,
    },
    Scroll {
        at: Point,
        dx: i32,
        dy: i32,
    },
    Type(Vec<Keysym>),
    Press {
        combo: Combo,
        hold: Duration,
    },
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

struct Request {
    identifier: String,
    missing: TandemError,
    action: Action,
    reply: async_channel::Sender<Answer<()>>,
}

#[derive(Default)]
pub(crate) struct Input {
    revoked: std::sync::atomic::AtomicBool,
    worker: async_lock::OnceCell<async_channel::Sender<Request>>,
    cancel: std::sync::Arc<std::sync::Mutex<Option<UnixStream>>>,
}

impl Drop for Input {
    fn drop(&mut self) {
        self.revoke();
    }
}

impl Input {
    pub(crate) fn revoked(&self) -> bool {
        self.revoked.load(std::sync::atomic::Ordering::SeqCst)
    }
    pub(crate) fn revoke(&self) {
        self.revoked
            .store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(worker) = self.worker.get() {
            worker.close();
        }
        if let Some(socket) = self.cancel.lock().unwrap().take() {
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
    }
}

impl Input {
    pub(crate) async fn send(
        &self,
        identifier: String,
        missing: TandemError,
        action: Action,
    ) -> Answer<()> {
        let worker = self
            .worker
            .get_or_try_init(|| async {
                let (send, recv) = async_channel::bounded::<Request>(1);
                let cancel = self.cancel.clone();
                thread::Builder::new()
                    .name("tandem-input".into())
                    .spawn(move || {
                        let mut session: Option<Session> = None;
                        while let Ok(request) = recv.recv_blocking() {
                            if recv.is_closed() {
                                break;
                            }
                            if session.as_ref().is_some_and(|s| !s.eis.connected()) {
                                session = None;
                            }
                            let result = (|| {
                                if session.is_none() {
                                    let next = Session::open(request.identifier, request.missing)?;
                                    *cancel.lock().unwrap() = Some(next.eis.socket()?);
                                    session = Some(next);
                                } else if let Some(current) = session.as_mut()
                                    && current.identifier != request.identifier
                                {
                                    current.retarget(request.identifier)?;
                                }
                                if recv.is_closed() {
                                    return Err(
                                        io::Error::from(io::ErrorKind::ConnectionAborted).into()
                                    );
                                }
                                session.as_mut().unwrap().send(&request.action)
                            })();
                            if result.is_err() {
                                session = None;
                                cancel.lock().unwrap().take();
                            }
                            let _ = request.reply.try_send(result);
                        }
                    })?;
                Ok::<_, io::Error>(send)
            })
            .await?;
        if self.revoked() {
            self.revoke();
            return Err(io::Error::from(io::ErrorKind::ConnectionAborted).into());
        }
        let (reply, result) = async_channel::bounded(1);
        worker
            .send(Request {
                identifier,
                missing,
                action,
                reply,
            })
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::BrokenPipe))?;
        result
            .recv()
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::BrokenPipe))?
    }
}

struct Session {
    identifier: String,
    child: Child,
    control: UnixStream,
    said: Lines<BufReader<ChildStdout>>,
    eis: Eis,
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.control.shutdown(std::net::Shutdown::Both);
        let _ = self.child.wait();
    }
}

impl Session {
    fn open(identifier: String, missing: TandemError) -> Answer<Self> {
        let (control, theirs) = UnixStream::pair()?;
        let mut remote = Command::new(status::screencast::program())
            .args(["--window", &identifier, "remote", "--confined"])
            .stdin(Stdio::from(OwnedFd::from(theirs)))
            .stdout(Stdio::piped())
            .spawn()?;
        let mut said = BufReader::new(remote.stdout.take().expect("stdout is piped")).lines();
        if !said
            .next()
            .is_some_and(|line| line.is_ok_and(|line| line == "ready"))
        {
            drop(control);
            let _ = remote.wait();
            return Err(missing);
        }
        let connect = || -> io::Result<Eis> {
            let (ours, theirs) = UnixStream::pair()?;
            hand_over(&control, Some(&theirs))?;
            drop(theirs);
            Eis::connect(ours, format!("window:{identifier}"))
        };
        let eis = match connect() {
            Ok(eis) => eis,
            Err(error) => {
                drop(control);
                let _ = remote.wait();
                return Err(error.into());
            }
        };
        Ok(Self {
            identifier,
            child: remote,
            control,
            said,
            eis,
        })
    }

    fn retarget(&mut self, identifier: String) -> io::Result<()> {
        let len = u16::try_from(identifier.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
        self.control.write_all(&[0])?;
        self.control.write_all(&len.to_be_bytes())?;
        self.control.write_all(identifier.as_bytes())?;
        if self.said.next().transpose()?.as_deref() != Some("synced") {
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        self.eis.retarget(format!("window:{identifier}"));
        self.identifier = identifier;
        Ok(())
    }

    fn send(&mut self, action: &Action) -> Answer<()> {
        self.eis.refresh()?;
        perform(&self.eis, action)?;
        self.eis.sync()?;
        hand_over(&self.control, None)?;
        let mut dropped = None;
        loop {
            let line = self
                .said
                .next()
                .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof))??;
            match line.as_str() {
                "synced" => break,
                "dropped held" => dropped = Some(Dropped::Held),
                "dropped elsewhere" => dropped = dropped.or(Some(Dropped::Elsewhere)),
                _ => {}
            }
        }
        match dropped {
            None => Ok(()),
            Some(Dropped::Held) => Err(TandemError::Busy(t!(L10N, "tandem-error-input-held"))),
            Some(Dropped::Elsewhere) => {
                Err(TandemError::Busy(t!(L10N, "tandem-error-input-dropped")))
            }
        }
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
        Action::Drag {
            from,
            to,
            button,
            modifiers,
        } => {
            let held = modifiers
                .iter()
                .map(|sym| eis.keys().press(*sym))
                .collect::<Answer<Vec<_>>>()?;
            for press in &held {
                eis.press(*press, true)
            }
            eis.move_to(*from);
            eis.button(button_code(*button), true);
            for step in 1..=DRAG_STEPS {
                eis.wait(DRAG_INTERVAL)?;
                let part = f64::from(step) / f64::from(DRAG_STEPS);
                eis.move_to((
                    from.0 + (to.0 - from.0) * part,
                    from.1 + (to.1 - from.1) * part,
                ));
            }
            eis.wait(DRAG_INTERVAL)?;
            eis.button(button_code(*button), false);
            for press in held.into_iter().rev() {
                eis.press(press, false)
            }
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
    eis.wait(hold)?;
    held.iter().rev().for_each(|press| eis.press(*press, false));
    Ok(())
}
