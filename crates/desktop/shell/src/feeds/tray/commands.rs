use std::rc::Rc;

use async_channel::{Receiver, Sender};
use async_executor::Task;
use futures_lite::future;
use serde_json::json;
use status::bus;
use zbus::Connection;

use super::item;
use super::items::{Items, Refresher};
use super::menu::{Menu, ROOT};
use crate::lanes::Lanes;
use feeds::Notifier;

const MENU_TOPIC: &str = "trayMenu";

pub(super) enum Command {
    Refresh(String, String),
    Activate(String),
    Menu(String),
    CloseMenu,
    Submenu(i32, bool),
    Choose(i32),
}

struct Open {
    menu: Menu,
    submenus: Sender<i32>,
    _shown: Task<()>,
}

pub(super) async fn serve(
    connection: Connection,
    items: Items,
    menus: Notifier,
    refreshes: Rc<Lanes<Refresher>>,
    commands: Receiver<Command>,
) {
    let mut open: Option<Open> = None;
    while let Ok(command) = commands.recv().await {
        match command {
            Command::Refresh(bus, path) => refreshes.push((bus, path)),
            Command::Activate(id) => {
                if let Some(found) = items.address(&id) {
                    item::activate(&connection, &found).await;
                }
            }
            Command::Menu(id) => {
                close(&menus, &mut open).await;
                let found = items.address(&id);
                if let Some(menu) = found.and_then(|item| Menu::of(&connection, item)) {
                    let (submenus, opened) = async_channel::unbounded();
                    let showing = show(menu.clone(), menus.clone(), opened);
                    let shown = bus::spawn(async {
                        if let Err(error) = showing.await {
                            eprintln!("roof: a tray menu stopped: {error}");
                        }
                    });
                    open = Some(Open {
                        menu,
                        submenus,
                        _shown: shown,
                    });
                }
            }
            Command::CloseMenu => close(&menus, &mut open).await,
            Command::Submenu(entry, true) => {
                if let Some(open) = &open {
                    let _ = open.submenus.try_send(entry);
                }
            }
            Command::Submenu(entry, false) => {
                if let Some(open) = &open {
                    open.menu.event(entry, "closed").await;
                }
            }
            Command::Choose(entry) => {
                if let Some(open) = &open {
                    open.menu.event(entry, "clicked").await;
                }
            }
        }
    }
}

enum Step {
    Submenu(i32),
    Changed,
    Closed,
}

async fn show(menu: Menu, menus: Notifier, submenus: Receiver<i32>) -> zbus::Result<()> {
    let updates = menu.follow().await?;
    menu.about_to_show(ROOT).await;
    menu.event(ROOT, "opened").await;
    loop {
        let entries = menu.load().await;
        menus.publish(
            MENU_TOPIC,
            json!({ "id": menu.id, "entries": entries }).to_string(),
        );
        loop {
            let step = future::or(
                async { Ok(submenus.recv().await.map_or(Step::Closed, Step::Submenu)) },
                async { updates.changed().await.map(|_| Step::Changed) },
            )
            .await?;
            match step {
                Step::Submenu(entry) => {
                    let stale = menu.about_to_show(entry).await;
                    menu.event(entry, "opened").await;
                    if stale {
                        break;
                    }
                }
                Step::Changed => break,
                Step::Closed => return Ok(()),
            }
        }
    }
}

async fn close(menus: &Notifier, open: &mut Option<Open>) {
    if let Some(open) = open.take() {
        open.menu.event(ROOT, "closed").await;
        menus.publish(MENU_TOPIC, "null".into());
    }
}
