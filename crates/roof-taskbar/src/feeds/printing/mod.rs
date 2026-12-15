mod queue;

use std::collections::VecDeque;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::thread;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use futures_lite::{StreamExt, future, stream};
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, MessageStream};

use queue::{Finished, Queue};
use roof_status::Notifier;

const NAME: &str = "com.lantharos.Settings";
const PATH: &str = "/com/lantharos/Settings/Printing";
const INTERFACE: &str = "com.lantharos.Settings.Printing";
const BUS: &str = "org.freedesktop.DBus";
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
                    eprintln!("roof-taskbar: printing stopped: {error}");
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
    Signal(Message),
    Stopped,
}

async fn serve(notifier: Notifier, cancels: Receiver<Cancel>) -> zbus::Result<()> {
    let connection = Connection::session().await?;
    let mut signals = follow(&connection).await?;
    let mut finished = VecDeque::new();
    let mut serial = 0u64;
    publish(&connection, &notifier, &finished).await;
    loop {
        let step = future::or(
            async { cancels.recv().await.map_or(Step::Stopped, Step::Cancel) },
            async {
                signals
                    .next()
                    .await
                    .and_then(Result::ok)
                    .map_or(Step::Stopped, Step::Signal)
            },
        )
        .await;
        match step {
            Step::Cancel(cancel) => {
                let _ = connection
                    .call_method(
                        Some(NAME),
                        PATH,
                        Some(INTERFACE),
                        "CancelJob",
                        &(cancel.printer, cancel.job),
                    )
                    .await;
            }
            Step::Signal(message) => {
                let mut pending = Some(message);
                while let Some(message) = pending {
                    if let Some(event) = Finished::read(&message, &mut serial) {
                        if finished.len() == KEPT_FINISHED {
                            finished.pop_front();
                        }
                        finished.push_back(event);
                    }
                    pending = future::poll_once(signals.next())
                        .await
                        .flatten()
                        .and_then(Result::ok);
                }
            }
            Step::Stopped => return Ok(()),
        }
        publish(&connection, &notifier, &finished).await;
    }
}

async fn follow(
    connection: &Connection,
) -> zbus::Result<impl futures_lite::Stream<Item = zbus::Result<Message>>> {
    let service = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NAME)
        .path(PATH)
        .interface(INTERFACE)
        .build()?;
    let owner = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .member("NameOwnerChanged")
        .arg(0, NAME)
        .build()?;
    Ok(stream::or(
        MessageStream::for_match_rule(service, connection, None).await?,
        MessageStream::for_match_rule(owner, connection, None).await?,
    ))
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
