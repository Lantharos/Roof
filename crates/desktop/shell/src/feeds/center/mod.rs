mod calendar;
mod daemon;
mod gtk;
mod history;
mod lock;
mod markup;
mod media;
mod screensaver;
mod sharing;
mod sound;
mod store;

use std::env;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::{Arc, Mutex};
use std::thread;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use futures_lite::{StreamExt, future};
use serde_json::Value;
use status::bus;
use zbus::{Connection, Proxy};

pub(crate) use media::Players;
pub(crate) use sharing::Sharing;

use daemon::{Closed, Notifications, PATH, destination};
use feeds::Notifier;
use feeds::bus::{Bus, watch_on};
use lock::{LOCK_INTERFACE, LOCK_PATH, LockScreen};

const NAME: &str = "org.freedesktop.Notifications";

enum Command {
    Dismiss(Vec<u32>),
    Seen(Vec<u32>),
    Changed,
    Expire(u32),
    Register(String),
    Invoke(u32, String, Option<String>),
    Reply(u32, String),
    Media(String, &'static str),
}

pub(crate) struct Center {
    notifier: Notifier,
    woken: OwnedFd,
    commands: Sender<Command>,
    calendar: async_channel::Sender<calendar::Request>,
    artwork: async_channel::Sender<media::Event>,
}

impl Center {
    pub(crate) fn start(players: Players) -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let (commands, received) = async_channel::unbounded();
        let notifications = Notifications {
            store: Default::default(),
            notifier: notifier.clone(),
            commands: commands.clone(),
        };
        let lock = LockScreen {
            store: notifications.store.clone(),
            media: Arc::new(Mutex::new("null".into())),
            commands: commands.clone(),
            locker: env::current_exe()?.with_file_name("monument"),
        };
        let shown = media::Shown {
            media: lock.media.clone(),
            commands: commands.clone(),
        };
        thread::Builder::new()
            .name("roof-notifications".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(serve(notifications, lock, received)) {
                    eprintln!("roof: notifications stopped: {error}");
                }
            })?;
        let (calendar, requests) = async_channel::unbounded();
        calendar::watch(notifier.clone(), requests);
        let covers = media::Artwork::new();
        let artwork = covers.events();
        watch_on(
            Bus::Session,
            "media",
            notifier.clone(),
            move |bus, notifier| media::follow(bus, notifier, players, shown, covers),
        );
        watch_on(
            Bus::Session,
            "screensaver",
            notifier.clone(),
            screensaver::follow,
        );
        Ok(Self {
            notifier,
            woken,
            commands,
            calendar,
            artwork,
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

    fn receive_with_activation(
        &mut self,
        topic: &str,
        json: &str,
        token: &mut dyn FnMut() -> Option<String>,
    ) -> bool {
        let request = || serde_json::from_str::<Value>(json).ok();
        let command = match topic {
            "calendar" => {
                return serde_json::from_str(json)
                    .is_ok_and(|request| self.calendar.try_send(request).is_ok());
            }
            "notifications" => request().and_then(|asked| notification_command(&asked, token)),
            "media" => request().and_then(|asked| media_command(&asked)),
            "artwork" => {
                return serde_json::from_str(json)
                    .is_ok_and(|shown| self.artwork.try_send(media::Event::Shown(shown)).is_ok());
            }
            _ => None,
        };
        command.is_some_and(|command| self.commands.try_send(command).is_ok())
    }
}

fn notification_command(
    request: &Value,
    token: &mut dyn FnMut() -> Option<String>,
) -> Option<Command> {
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
        "seen" => Command::Seen(
            request["ids"]
                .as_array()?
                .iter()
                .filter_map(|id| Some(id.as_u64()? as u32))
                .collect(),
        ),
        "expire" => Command::Expire(id),
        "invoke" => Command::Invoke(id, text("key"), token()),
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

async fn serve(
    notifications: Notifications,
    lock: LockScreen,
    commands: Receiver<Command>,
) -> zbus::Result<()> {
    let connection = bus::exposed().await?;
    connection
        .object_server()
        .at(PATH, notifications.clone())
        .await?;
    connection.object_server().at(LOCK_PATH, lock).await?;
    history::restore(&notifications);
    gtk::serve(&connection, notifications.clone()).await?;
    connection.request_name(NAME).await?;
    let policies = follow_policies(&connection, &notifications);
    let commanded = async {
        while let Ok(command) = commands.recv().await {
            run(&connection, &notifications, command).await;
        }
        Ok(())
    };
    future::or(policies, commanded).await
}

async fn follow_policies(
    connection: &Connection,
    notifications: &Notifications,
) -> zbus::Result<()> {
    let dconf = Proxy::new(
        connection,
        "ca.desrt.dconf",
        "/ca/desrt/dconf/Writer/user",
        "ca.desrt.dconf.Writer",
    )
    .await?;
    let mut changes = dconf.receive_signal("Notify").await?;
    while let Some(change) = changes.next().await {
        let body = change.body();
        let (path, _, _) = body.deserialize::<(&str, Vec<&str>, &str)>()?;
        if !settings::NotificationPolicy::affected_by(path) {
            continue;
        }
        let mut store = notifications.store.lock().expect("never poisoned");
        if store.refresh_policies() {
            notifications.publish(&store);
        }
    }
    Ok(())
}

async fn run(connection: &Connection, notifications: &Notifications, command: Command) {
    let (id, reply, value, token) = match command {
        Command::Register(app) => {
            let changes = settings::Snapshot::current().remember_notifier(&app);
            if !changes.is_empty()
                && adler_apps::find_app(&app).is_some()
                && let Err(error) = settings::change(connection, &changes).await
            {
                eprintln!("roof: remembering notification settings for {app}: {error}");
            }
            return;
        }
        Command::Dismiss(ids) => {
            for id in ids {
                notifications.close(connection, id, Closed::Dismissed).await;
            }
            return;
        }
        Command::Seen(ids) => {
            if notifications
                .store
                .lock()
                .expect("never poisoned")
                .see(&ids)
            {
                history::save(notifications).await;
                announce(connection).await;
            }
            return;
        }
        Command::Changed => {
            history::save(notifications).await;
            return announce(connection).await;
        }
        Command::Expire(id) => return notifications.close(connection, id, Closed::Expired).await,
        Command::Media(bus, method) => return media::control(connection, &bus, method).await,
        Command::Invoke(id, key, token) => (id, false, key, token),
        Command::Reply(id, text) => (id, true, text, None),
    };
    let found = notifications
        .store
        .lock()
        .expect("never poisoned")
        .get(id)
        .filter(|entry| entry.policy.enabled)
        .map(|entry| (entry.sender.clone(), entry.resident, entry.gtk.clone()));
    let Some((sender, resident, gtk)) = found else {
        return;
    };
    if let Some(notice) = gtk {
        notice.invoke(connection, &value, token).await;
        notifications.close(connection, id, Closed::Dismissed).await;
        return;
    }
    if let Some(emitter) = destination(connection, &sender) {
        if let Some(token) = token {
            let _ = Notifications::activation_token(&emitter, id, &token).await;
        }
        if reply {
            let _ = Notifications::notification_replied(&emitter, id, &value).await;
        } else {
            let _ = Notifications::action_invoked(&emitter, id, &value).await;
        }
    }
    if !resident {
        notifications.close(connection, id, Closed::Dismissed).await;
    }
}

async fn announce(connection: &Connection) {
    let _ = connection
        .emit_signal(None::<()>, LOCK_PATH, LOCK_INTERFACE, "Changed", &())
        .await;
}
