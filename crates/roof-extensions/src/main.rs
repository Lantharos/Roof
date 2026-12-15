mod engine;
mod inbox;
mod ops;
mod service;

use std::sync::Arc;
use std::thread;
use std::time::Instant;

use async_executor::Executor;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use zbus::connection;

use engine::Engine;
use inbox::Message;
use ops::Ops;
use ops::dbus::Buses;
use ops::dconf::Dconf;
use service::{Answers, Extensions};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

const RUNTIME: &str = include_str!(concat!(env!("OUT_DIR"), "/runtime.js"));
const API_VERSIONS: [u32; 1] = [1];
const SANDBOX_LEAVES_OUT: [&str; 6] = ["wallpaper", "screen-effects", "audio-levels", "typing", "file-actions", "listen"];

fn main() -> Result<(), Error> {
    let (outbox, inbox) = inbox::channel()?;
    let executor = Arc::new(Executor::new());
    let running = executor.clone();
    thread::Builder::new()
        .name("roof-extensions-bus".into())
        .spawn(move || zbus::block_on(running.run(futures_lite::future::pending::<()>())))?;
    let answers = Arc::new(Answers::default());
    let extensions = Extensions::new(
        outbox.clone(),
        answers.clone(),
        API_VERSIONS.to_vec(),
        SANDBOX_LEAVES_OUT.map(String::from).to_vec(),
    );
    let session = zbus::block_on(
        connection::Builder::session()?
            .serve_at(service::PATH, extensions)?
            .build(),
    )?;
    let buses = Buses::new(executor, session.clone());
    let ops = Ops::new(outbox, buses, answers, Dconf::new()?);
    let mut engine = Engine::new(RUNTIME, ops)?;
    zbus::block_on(session.request_name(service::NAME))?;
    loop {
        let timeout = engine
            .next_deadline()
            .map(|deadline| deadline.saturating_duration_since(Instant::now()))
            .map(|left| Timespec::try_from(left).expect("timers are near"));
        let (woken, changed) = {
            let mut fds = [
                PollFd::new(&inbox.fd(), PollFlags::IN),
                PollFd::new(&engine.ops().dconf.fd(), PollFlags::IN),
            ];
            poll(&mut fds, timeout.as_ref())?;
            (!fds[0].revents().is_empty(), !fds[1].revents().is_empty())
        };
        if changed && let Some(id) = engine.ops().dconf_changed() {
            engine.receive(Message::Event(id, "null".into()))?;
        }
        if woken {
            for message in inbox.drain() {
                engine.receive(message)?;
            }
        }
        engine.fire_due()?;
    }
}
