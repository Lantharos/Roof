mod calendar;
mod daemon;
mod markup;
mod media;
mod store;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use adler::{Feed, Update};
use serde_json::Value;
use zbus::Connection;

use super::bus::{Bus, watch_on};
use super::notifier::Notifier;
use daemon::{Closed, Notifications, PATH, signal};

const NAME: &str = "org.freedesktop.Notifications";

enum Command {
    Dismiss(Vec<u32>),
    Expire(u32),
    Invoke(u32, String),
    Activate(u32),
    Reply(u32, String),
    Media(String, &'static str),
}

pub(crate) struct Center {
    notifier: Notifier,
    woken: OwnedFd,
    commands: Sender<Command>,
}

impl Center {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let (commands, received) = mpsc::channel();
        let notifications = Notifications {
            store: Default::default(),
            notifier: notifier.clone(),
        };
        thread::Builder::new()
            .name("roof-notifications".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(serve(notifications, received)) {
                    eprintln!("roof: notifications stopped: {error}");
                }
            })?;
        calendar::watch(notifier.clone());
        watch_on(Bus::Session, "media", notifier.clone(), media::follow);
        Ok(Self {
            notifier,
            woken,
            commands,
        })
    }
}

impl Feed for Center {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        let Ok(request) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let command = match topic {
            "notifications" => notification_command(&request),
            "media" => media_command(&request),
            _ => None,
        };
        command.is_some_and(|command| self.commands.send(command).is_ok())
    }
}

fn notification_command(request: &Value) -> Option<Command> {
    let id = request["id"].as_u64().unwrap_or_default() as u32;
    let text = |key: &str| request[key].as_str().unwrap_or_default().to_owned();
    Some(match request["action"].as_str()? {
        "dismiss" => Command::Dismiss(
            request["ids"]
                .as_array()?
                .iter()
                .filter_map(|id| Some(id.as_u64()? as u32))
                .collect(),
        ),
        "expire" => Command::Expire(id),
        "invoke" => Command::Invoke(id, text("key")),
        "activate" => Command::Activate(id),
        "reply" => Command::Reply(id, text("text")),
        _ => return None,
    })
}

fn media_command(request: &Value) -> Option<Command> {
    let method = match request["action"].as_str()? {
        "previous" => "Previous",
        "toggle" => "PlayPause",
        "next" => "Next",
        "raise" => "Raise",
        _ => return None,
    };
    Some(Command::Media(request["bus"].as_str()?.to_owned(), method))
}

async fn serve(notifications: Notifications, commands: Receiver<Command>) -> zbus::Result<()> {
    let connection = Connection::session().await?;
    connection
        .object_server()
        .at(PATH, notifications.clone())
        .await?;
    connection.request_name(NAME).await?;
    let worker = connection.clone();
    thread::Builder::new()
        .name("roof-notification-commands".into())
        .spawn(move || {
            for command in commands {
                zbus::block_on(run(&worker, &notifications, command));
            }
        })?;
    std::future::pending().await
}

async fn run(connection: &Connection, notifications: &Notifications, command: Command) {
    let (id, signalled) = match command {
        Command::Dismiss(ids) => {
            for id in ids {
                notifications.close(connection, id, Closed::Dismissed).await;
            }
            return;
        }
        Command::Expire(id) => return notifications.close(connection, id, Closed::Expired).await,
        Command::Media(bus, method) => return media::control(connection, &bus, method).await,
        Command::Invoke(id, key) => (id, Some(("ActionInvoked", key))),
        Command::Activate(id) => (id, Some(("ActionInvoked", "default".to_owned()))),
        Command::Reply(id, text) => (id, Some(("NotificationReplied", text))),
    };
    let found = notifications
        .store
        .lock()
        .expect("never poisoned")
        .get(id)
        .map(|entry| (entry.sender.clone(), entry.resident, entry.activatable));
    let Some((sender, resident, activatable)) = found else {
        return;
    };
    if let Some((name, value)) = signalled
        && (name != "ActionInvoked" || value != "default" || activatable)
    {
        signal(connection, &sender, name, &(id, value)).await;
    }
    if !resident {
        notifications.close(connection, id, Closed::Dismissed).await;
    }
}
