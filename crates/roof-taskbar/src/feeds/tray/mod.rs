mod icon;
mod item;
mod items;
mod menu;
mod watcher;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use adler::{Feed, Update};
use futures_lite::StreamExt;
use futures_lite::stream;
use serde_json::{Value, json};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream, connection};

use super::notifier::Notifier;
use item::ITEM;
use items::Items;
use watcher::{ITEM_PATH, Watcher};

const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const BUS: &str = "org.freedesktop.DBus";
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);

pub(super) enum Command {
    Refresh(String, String),
    Activate(String),
    Menu(String),
    Choose(String, i32),
}

pub(crate) struct Tray {
    notifier: Notifier,
    woken: OwnedFd,
    commands: Sender<Command>,
}

impl Tray {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let (commands, received) = mpsc::channel();
        let items = Items::new(notifier.clone());
        let menus = notifier.clone();
        let registered = commands.clone();
        thread::Builder::new()
            .name("roof-tray".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(host(items, menus, registered, received)) {
                    eprintln!("roof: the tray stopped: {error}");
                }
            })?;
        Ok(Self {
            notifier,
            woken,
            commands,
        })
    }
}

impl Feed for Tray {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "tray" {
            return false;
        }
        let Ok(request) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        let id = request["id"].as_str().unwrap_or_default().to_owned();
        let command = match request["action"].as_str() {
            Some("activate") => Command::Activate(id),
            Some("menu") => Command::Menu(id),
            Some("choose") => Command::Choose(id, request["entry"].as_i64().unwrap_or(0) as i32),
            _ => return false,
        };
        let _ = self.commands.send(command);
        false
    }
}

async fn host(
    items: Items,
    menus: Notifier,
    registered: Sender<Command>,
    commands: Receiver<Command>,
) -> zbus::Result<()> {
    let connection = Connection::session().await?;
    let watcher = Watcher {
        items: items.clone(),
        commands: registered,
    };
    connection
        .object_server()
        .at("/StatusNotifierWatcher", watcher)
        .await?;
    connection.request_name(WATCHER).await?;
    let worker = (connection.clone(), items.clone());
    thread::Builder::new()
        .name("roof-tray-menus".into())
        .spawn(move || {
            for command in commands {
                zbus::block_on(run(&worker.0, &worker.1, &menus, command));
            }
        })?;
    let found = items.clone();
    thread::Builder::new()
        .name("roof-tray-discovery".into())
        .spawn(move || zbus::block_on(discover(found)))?;
    follow(&connection, &items).await
}

async fn run(connection: &Connection, items: &Items, menus: &Notifier, command: Command) {
    let id = match &command {
        Command::Refresh(bus, path) => return items.refresh(connection, bus, path).await,
        Command::Activate(id) | Command::Menu(id) | Command::Choose(id, _) => id,
    };
    let Some((bus, path, menu)) = items.address(id) else {
        return;
    };
    match (command, menu) {
        (Command::Activate(_), _) => item::activate(connection, (&bus, &path)).await,
        (Command::Menu(id), Some(menu)) => {
            let entries = menu::load(connection, &bus, &menu).await;
            menus.publish(
                "trayMenu",
                json!({ "id": id, "entries": entries }).to_string(),
            );
        }
        (Command::Choose(_, entry), Some(menu)) => {
            menu::choose(connection, &bus, &menu, entry).await
        }
        _ => {}
    }
}

async fn discover(items: Items) -> zbus::Result<()> {
    let connection = connection::Builder::session()
        .method_timeout(PROBE_TIMEOUT)
        .build()
        .await?;
    let reply = connection
        .call_method(
            Some(BUS),
            "/org/freedesktop/DBus",
            Some(BUS),
            "ListNames",
            &(),
        )
        .await?;
    let names: Vec<String> = reply.body().deserialize()?;
    for name in names.iter().filter(|name| name.starts_with(':')) {
        items.refresh(&connection, name, ITEM_PATH).await;
    }
    Ok(())
}

async fn follow(connection: &Connection, items: &Items) -> zbus::Result<()> {
    let signals = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(ITEM)
        .build()?;
    let changes = MatchRule::builder()
        .msg_type(Type::Signal)
        .member("PropertiesChanged")
        .arg(0, ITEM)
        .build()?;
    let owners = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(BUS)
        .member("NameOwnerChanged")
        .build()?;
    let mut messages = stream::or(
        MessageStream::for_match_rule(signals, connection, None).await?,
        stream::or(
            MessageStream::for_match_rule(changes, connection, None).await?,
            MessageStream::for_match_rule(owners, connection, None).await?,
        ),
    );
    while let Some(message) = messages.next().await {
        let message = message?;
        let header = message.header();
        if header
            .member()
            .is_some_and(|member| member == "NameOwnerChanged")
        {
            if let Ok((name, _, owner)) = message.body().deserialize::<(String, String, String)>()
                && owner.is_empty()
            {
                items.forget(&name);
            }
            continue;
        }
        let (Some(sender), Some(path)) = (header.sender(), header.path()) else {
            continue;
        };
        if items.knows(sender, path) {
            items.refresh(connection, sender, path).await;
        }
    }
    Ok(())
}
