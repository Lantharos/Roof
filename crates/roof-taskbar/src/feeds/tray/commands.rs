use async_channel::Receiver;
use futures_lite::{StreamExt, future};
use serde_json::json;
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use super::item;
use super::items::Items;
use super::menu::{Address, MENU, ROOT};
use roof_status::Notifier;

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
    id: String,
    bus: String,
    path: String,
    updates: MessageStream,
}

impl Open {
    fn address(&self) -> Address<'_> {
        Address {
            bus: &self.bus,
            path: &self.path,
        }
    }

    async fn changed(&mut self) {
        if self.updates.next().await.is_none() {
            future::pending::<()>().await;
        }
        while let Some(Some(_)) = future::poll_once(self.updates.next()).await {}
    }
}

enum Step {
    Command(Command),
    Changed,
    Stopped,
}

pub(super) async fn serve(
    connection: Connection,
    items: Items,
    menus: Notifier,
    commands: Receiver<Command>,
) {
    let mut open: Option<Open> = None;
    loop {
        let received = async { commands.recv().await.map_or(Step::Stopped, Step::Command) };
        let step = match open.as_mut() {
            Some(menu) => {
                future::or(received, async {
                    menu.changed().await;
                    Step::Changed
                })
                .await
            }
            None => received.await,
        };
        match step {
            Step::Command(command) => run(&connection, &items, &menus, &mut open, command).await,
            Step::Changed => {
                if let Some(menu) = &open {
                    publish(&connection, &menus, menu).await;
                }
            }
            Step::Stopped => return,
        }
    }
}

async fn run(
    connection: &Connection,
    items: &Items,
    menus: &Notifier,
    open: &mut Option<Open>,
    command: Command,
) {
    match command {
        Command::Refresh(bus, path) => items.refresh(connection, &bus, &path).await,
        Command::Activate(id) => {
            if let Some(found) = items.address(&id) {
                item::activate(connection, &found).await;
            }
        }
        Command::Menu(id) => {
            close(connection, menus, open).await;
            let Some(found) = items.address(&id) else {
                return;
            };
            let Some(path) = found.menu else {
                return;
            };
            let Ok(updates) = follow(connection, &found.bus, &path).await else {
                return;
            };
            let menu = open.insert(Open {
                id,
                bus: found.bus,
                path,
                updates,
            });
            menu.address().about_to_show(connection, ROOT).await;
            menu.address().event(connection, ROOT, "opened").await;
            publish(connection, menus, menu).await;
        }
        Command::CloseMenu => close(connection, menus, open).await,
        Command::Submenu(entry, true) => {
            if let Some(menu) = open {
                if menu.address().about_to_show(connection, entry).await {
                    publish(connection, menus, menu).await;
                }
                menu.address().event(connection, entry, "opened").await;
            }
        }
        Command::Submenu(entry, false) => {
            if let Some(menu) = open {
                menu.address().event(connection, entry, "closed").await;
            }
        }
        Command::Choose(entry) => {
            if let Some(menu) = open {
                menu.address().event(connection, entry, "clicked").await;
            }
        }
    }
}

async fn follow(connection: &Connection, bus: &str, path: &str) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(bus)
        .path(path)
        .interface(MENU)
        .build()?;
    MessageStream::for_match_rule(rule, connection, None).await
}

async fn publish(connection: &Connection, menus: &Notifier, menu: &Open) {
    let entries = menu.address().load(connection).await;
    menus.publish(
        MENU_TOPIC,
        json!({ "id": menu.id, "entries": entries }).to_string(),
    );
}

async fn close(connection: &Connection, menus: &Notifier, open: &mut Option<Open>) {
    if let Some(menu) = open.take() {
        menu.address().event(connection, ROOT, "closed").await;
        menus.publish(MENU_TOPIC, "null".into());
    }
}
