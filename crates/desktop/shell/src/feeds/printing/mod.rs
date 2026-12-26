mod queue;

use std::collections::VecDeque;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::thread;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use futures_lite::future;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message};

use feeds::Notifier;
use queue::{Finished, Queue};
use status::bus;
use status::signals::Signals;

const NAME: &str = "com.lantharos.Settings";
const PATH: &str = "/com/lantharos/Settings/Printing";
const INTERFACE: &str = "com.lantharos.Settings.Printing";
const TOPIC: &str = "printing";
const KEPT_FINISHED: usize = 4;

struct Cancel {
    printer: String,
    job: u32,
}

pub(crate) struct Printing {
    notifier: Notifier,
    woken: OwnedFd,
    cancels: Sender<Cancel>,
}

impl Printing {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let (cancels, received) = async_channel::unbounded();
        let publisher = notifier.clone();
        thread::Builder::new()
            .name("roof-printing".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(serve(publisher, received)) {
                    eprintln!("shell: printing stopped: {error}");
                }
            })?;
        Ok(Self {
            notifier,
            woken,
            cancels,
        })
    }
}

impl Feed for Printing {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != TOPIC {
            return false;
        }
        let Ok(request) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let cancel = Cancel {
            printer: request["printer"].as_str().unwrap_or_default().to_owned(),
            job: request["job"].as_u64().unwrap_or_default() as u32,
        };
        self.cancels.try_send(cancel).is_ok()
    }
}

enum Step {
    Cancel(Cancel),
    Signals(Vec<Message>),
    Stopped,
}

async fn serve(notifier: Notifier, cancels: Receiver<Cancel>) -> zbus::Result<()> {
    let connection = bus::session().await?;
    let service = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .path(PATH)
        .interface(INTERFACE)
        .build()?;
    let mut signals = Signals::follow(&connection, [service, bus::owner(NAME)?]).await?;
    let mut finished = VecDeque::new();
    let mut serial = 0u64;
    loop {
        signals
            .during(publish(&connection, &notifier, &finished))
            .await;
        let step = future::or(
            async { Ok(cancels.recv().await.map_or(Step::Stopped, Step::Cancel)) },
            async { signals.changed().await.map(Step::Signals) },
        )
        .await?;
        match step {
            Step::Cancel(cancel) => {
                let job = (cancel.printer, cancel.job);
                let _ = signals
                    .during(connection.call_method(
                        Some(NAME),
                        PATH,
                        Some(INTERFACE),
                        "CancelJob",
                        &job,
                    ))
                    .await;
            }
            Step::Signals(messages) => {
                for message in &messages {
                    if let Some(event) = Finished::read(message, &mut serial) {
                        if finished.len() == KEPT_FINISHED {
                            finished.pop_front();
                        }
                        finished.push_back(event);
                    }
                }
            }
            Step::Stopped => return Ok(()),
        }
    }
}

async fn publish(connection: &Connection, notifier: &Notifier, finished: &VecDeque<Finished>) {
    let Some(queue) = Queue::read(connection, finished).await else {
        return;
    };
    notifier.publish(
        TOPIC,
        json!({
            "jobs": queue.jobs,
            "statuses": queue.statuses,
            "finished": finished.iter().map(Finished::json).collect::<Vec<_>>(),
        })
        .to_string(),
    );
}
