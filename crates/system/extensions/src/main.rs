mod decoder;
mod engine;
mod inbox;
mod ops;
mod sandbox;
mod service;

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use adler_engine::{Interface, interface};
use async_executor::Executor;
use i18n::{Localizer, localizer};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use smallvec::{SmallVec, smallvec};
use zbus::connection;

use engine::Engine;
use inbox::Message;
use ops::Ops;
use ops::dbus::Buses;
use service::{Answers, Extensions};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

static L10N: Localizer = localizer!("../../../locales", ["system"]);
const RUNTIME: Interface = interface!("runtime");
const LONGEST_CALL: Duration = Duration::from_secs(10);
const API_VERSIONS: [u32; 1] = [1];
const SANDBOX_LEAVES_OUT: [&str; 6] = [
    "wallpaper",
    "screen-effects",
    "audio-levels",
    "typing",
    "file-actions",
    "listen",
];

fn report(handled: Result<(), Error>) {
    if let Err(error) = handled {
        eprintln!("roof-extensions: {error}");
    }
}

fn main() -> Result<(), Error> {
    luft_dbus::panics::report();
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("--decode") {
        return decoder::run();
    }
    if mode.as_deref() == Some("--isolate") {
        return sandbox::isolate();
    }
    let (outbox, inbox) = inbox::channel()?;
    let mut engine = if mode.as_deref() == Some("--host") {
        let ops = Ops::new(outbox, None, Arc::default());
        Engine::new(interface!("host"), ops, None)?
    } else {
        i18n::translate(&L10N);
        let executor = Arc::new(Executor::new());
        let answers = Arc::new(Answers::default());
        let extensions = Extensions::new(
            outbox.clone(),
            answers.clone(),
            API_VERSIONS.to_vec(),
            SANDBOX_LEAVES_OUT.map(String::from).to_vec(),
        );
        let session = zbus::block_on(
            connection::Builder::session()
                .serve_at(
                    service::files::PATH,
                    service::files::FileActions(extensions.clone()),
                )
                .serve_at(service::PATH, extensions)
                .build(),
        )?;
        let running = executor.clone();
        let connection = session.clone();
        let events = outbox.clone();
        thread::Builder::new()
            .name("roof-extensions-bus".into())
            .spawn(move || {
                zbus::block_on(running.run(connection.closed()));
                events.close();
            })?;
        let buses = Buses::new(executor, session.clone());
        let ops = Ops::new(outbox, Some(buses), answers);
        let engine = Engine::new(RUNTIME, ops, Some(LONGEST_CALL))?;
        zbus::block_on(session.request_name(service::NAME))?;
        engine
    };
    loop {
        let timeout = engine
            .next_deadline()
            .map(|deadline| deadline.saturating_duration_since(Instant::now()))
            .and_then(|left| Timespec::try_from(left).ok());
        let tasks = engine.tasks();
        let (woken, changed, posted, jumped, visual) = {
            let ops = engine.ops();
            let mut fds: SmallVec<[PollFd; 5]> = smallvec![
                PollFd::from_borrowed_fd(inbox.fd(), PollFlags::IN),
                PollFd::from_borrowed_fd(ops.files.fd(), PollFlags::IN),
                PollFd::new(tasks, PollFlags::IN),
            ];
            if let Some(clock) = &ops.clock {
                fds.push(PollFd::from_borrowed_fd(clock.fd(), PollFlags::IN));
            }
            if let Some(socket) = &ops.graphics {
                let mut wanted = PollFlags::IN;
                wanted.set(PollFlags::OUT, !ops.undrawn.is_empty());
                fds.push(PollFd::new(socket, wanted));
            }
            poll(&mut fds, timeout.as_ref())?;
            let ready = |index: usize| fds.get(index).is_some_and(|fd| !fd.revents().is_empty());
            (
                ready(0),
                ready(1),
                ready(2),
                ops.clock.is_some() && ready(3),
                ops.graphics.is_some() && ready(fds.len() - 1),
            )
        };
        let mut messages = inbox::Messages::new();
        if posted {
            tasks.clear_wake()?;
        }
        if jumped && let Some(clock) = &engine.ops().clock {
            clock.jumped();
            messages.push(Message::Event(clock.id, "null".into()));
        }
        if changed {
            let changed = engine.ops().files.changed();
            messages.extend(
                changed
                    .into_iter()
                    .map(|id| Message::Event(id, "null".into())),
            );
        }
        if visual {
            let ops = engine.ops();
            report(ops.flush_graphics().map_err(Error::from));
            let mut buf = [0u8; 65536];
            let socket = ops.graphics.as_ref().expect("polled");
            while let Ok(n) = socket.recv(&mut buf) {
                if let Ok(text) = String::from_utf8(buf[..n].to_vec()) {
                    messages.push(Message::Event(ops.visuals, text));
                }
            }
        }
        if woken {
            let Some(incoming) = inbox.drain() else {
                return Ok(());
            };
            messages.extend(incoming);
        }
        for message in messages {
            report(engine.receive(message));
        }
        report(engine.fire_due());
        engine.run_tasks();
    }
}
