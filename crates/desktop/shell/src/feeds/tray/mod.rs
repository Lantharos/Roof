mod commands;
mod icon;
mod item;
mod items;
mod menu;
mod watcher;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::rc::Rc;
use std::time::Duration;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use serde_json::Value;
use status::bus::{self, Signals};
use zbus::message::Type;
use zbus::{Connection, MatchRule, connection};

use crate::lanes::Lanes;
use commands::Command;
use feeds::Notifier;
use item::ITEM;
use items::{Items, Refresher};
use watcher::{ITEM_PATH, WATCHER, WATCHER_PATH, Watcher};

const BUS: &str = "org.freedesktop.DBus";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);

pub(crate) struct Tray {
    notifier: Notifier,
    woken: OwnedFd,
    commands: Sender<Command>,
}

impl Tray {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let (commands, received) = async_channel::unbounded();
        let items = Items::new(notifier.clone());
        let menus = notifier.clone();
        let registered = commands.clone();
        bus::run("the tray stopped", move || {
            host(items, menus, registered, received)
        });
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
        let id = || request["id"].as_str().unwrap_or_default().to_owned();
        let entry = || request["entry"].as_i64().unwrap_or_default() as i32;
        let command = match request["action"].as_str() {
            Some("activate") => Command::Activate(id()),
            Some("menu") => Command::Menu(id()),
            Some("closeMenu") => Command::CloseMenu,
            Some("submenu") => Command::Submenu(entry(), request["opened"] == true),
            Some("choose") => Command::Choose(entry()),
            _ => return false,
        };
        let _ = self.commands.try_send(command);
        false
    }
}

async fn host(
    items: Items,
    menus: Notifier,
    registered: Sender<Command>,
    commands: Receiver<Command>,
) -> zbus::Result<()> {
    let connection = bus::exposed().await?;
    let watcher = Watcher {
        items: items.clone(),
        commands: registered,
    };
    connection.object_server().at(WATCHER_PATH, watcher).await?;
    connection.request_name(WATCHER).await?;
    connection
        .emit_signal(
            None::<()>,
            WATCHER_PATH,
            WATCHER,
            "StatusNotifierHostRegistered",
            &(),
        )
        .await?;
    let refresher = Refresher {
        connection: connection.clone(),
        items: items.clone(),
    };
    let refreshes = Rc::new(Lanes::new(refresher));
    bus::spawn(commands::serve(
        connection.clone(),
        items.clone(),
        menus,
        refreshes.clone(),
        commands,
    ))
    .detach();
    let discovering = refreshes.clone();
    bus::spawn(async {
        if let Err(error) = discover(discovering).await {
            eprintln!("roof: tray items from before aren't shown: {error}");
        }
    })
    .detach();
    follow(&connection, &items, &refreshes).await
}

async fn discover(refreshes: Rc<Lanes<Refresher>>) -> zbus::Result<()> {
    let probe = connection::Builder::session()
        .method_timeout(PROBE_TIMEOUT)
        .build()
        .await?;
    let reply = probe
        .call_method(
            Some(BUS),
            "/org/freedesktop/DBus",
            Some(BUS),
            "ListNames",
            &(),
        )
        .await?;
    let names: Vec<String> = reply.body().deserialize()?;
    for name in names.into_iter().filter(|name| name.starts_with(':')) {
        let found = probe
            .call_method(
                Some(name.as_str()),
                ITEM_PATH,
                Some(PROPERTIES),
                "Get",
                &(ITEM, "Id"),
            )
            .await;
        if found.is_ok() {
            refreshes.push((name, ITEM_PATH.to_owned()));
        }
    }
    Ok(())
}

async fn follow(
    connection: &Connection,
    items: &Items,
    refreshes: &Lanes<Refresher>,
) -> zbus::Result<()> {
    let signals = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(ITEM)
        .build()?;
    let changes = MatchRule::builder()
        .msg_type(Type::Signal)
        .member("PropertiesChanged")
        .arg(0, ITEM)
        .build()?;
    let messages = Signals::follow(connection, [signals, changes, bus::departures()?]).await?;
    loop {
        let message = messages.next().await?;
        let header = message.header();
        if header
            .member()
            .is_some_and(|member| member == "NameOwnerChanged")
        {
            if let Ok((name, _, _)) = message.body().deserialize::<(String, String, String)>() {
                items.forget(connection, &name).await;
            }
            continue;
        }
        let (Some(sender), Some(path)) = (header.sender(), header.path()) else {
            continue;
        };
        if items.knows(sender, path) {
            refreshes.push((sender.to_string(), path.to_string()));
        }
    }
}
