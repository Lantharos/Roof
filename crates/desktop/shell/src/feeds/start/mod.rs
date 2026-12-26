mod files;
mod pages;
mod policy;
mod rates;

use std::os::fd::BorrowedFd;
use std::thread;

use adler::{Feed, Update};
use async_channel::{Receiver, Sender};
use feeds::outbox::{self, Inbox, Outbox};
use futures_lite::future;
use serde::Deserialize;
use serde_json::{Value, json};
use settings::{Changes, change};
use zbus::Connection;

pub(crate) struct Start {
    inbox: Inbox,
    requests: Sender<Request>,
}

#[derive(Deserialize, Default)]
struct Request {
    layout: Option<Value>,
    known: Option<Vec<String>>,
    favorites: Option<Vec<String>>,
    history: Option<Value>,
    query: Option<String>,
    language: Option<String>,
    #[serde(default)]
    prepare: bool,
    #[serde(default)]
    rates: bool,
}

impl Start {
    pub(crate) fn new() -> Result<Self, adler::Error> {
        let (updates, inbox) = outbox::channel()?;
        let (requests, events) = async_channel::unbounded();
        thread::Builder::new()
            .name("shell-start".into())
            .spawn(move || {
                if let Err(error) = zbus::block_on(run(updates, events)) {
                    eprintln!("shell: Start stopped: {error}");
                }
            })?;
        Ok(Self { inbox, requests })
    }
}

impl Feed for Start {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        topic == "start"
            && serde_json::from_str(json).is_ok_and(|r| self.requests.try_send(r).is_ok())
    }
}

async fn run(updates: Outbox, events: Receiver<Request>) -> zbus::Result<()> {
    let history = glib::user_state_dir().join("kestrel/launches.json");
    let saved = std::fs::read(&history)
        .ok()
        .and_then(|data| serde_json::from_slice::<Value>(&data).ok())
        .filter(Value::is_object)
        .unwrap_or(json!({}));
    updates.send("launch-history", saved.to_string());
    let connection = Connection::session().await?;
    let (queries, searches) = async_channel::bounded(1);
    let (want_rates, currencies) = async_channel::bounded(1);
    let (prepare, recent) = async_channel::bounded(1);
    let worker = async {
        let mut listed = None;
        while let Ok(mut event) = events.recv().await {
            if let Some(query) = event.query.take() {
                let _ = queries.force_send(query);
            }
            if event.prepare {
                let _ = prepare.try_send(());
            }
            if event.rates {
                let _ = want_rates.try_send(());
            }
            if let Some(language) = event.language.take()
                && listed.as_ref() != Some(&language)
            {
                listed = Some(language.clone());
                match blocking::unblock(move || pages::read(&language)).await {
                    Some(pages) => updates.send("settings-pages", pages),
                    None => eprintln!("shell: Settings' list of pages can't be read"),
                }
            }
            if let Some(entries) = event.history.take() {
                let path = history.clone();
                blocking::unblock(move || store(&path, &entries.to_string())).await;
            }
            if let Err(error) = event.save(&connection).await {
                eprintln!("shell: app pins could not be saved: {error}");
            }
        }
    };
    let find = files::find(&connection, &updates, searches);
    let refresh = files::refresh(&connection, &updates, recent);
    let rates = rates::watch(&updates, currencies);
    let access = policy::watch(&updates, &queries);
    future::or(
        worker,
        future::or(future::or(find, refresh), future::or(rates, access)),
    )
    .await;
    Ok(())
}

impl Request {
    async fn save(self, connection: &Connection) -> zbus::Result<()> {
        let mut changes = Changes::new();
        if let Some(layout) = self.layout {
            changes.insert(
                "/com/lantharos/luft/gust-layout".into(),
                Some(layout.to_string().into()),
            );
        }
        if let Some(ids) = self.known {
            changes.insert(
                "/com/lantharos/luft/gust-known-apps".into(),
                Some(ids.into()),
            );
        }
        if let Some(ids) = self.favorites {
            changes.insert("/com/lantharos/luft/favorite-apps".into(), Some(ids.into()));
        }
        if !changes.is_empty() {
            change(connection, &changes).await?;
        }
        Ok(())
    }
}

fn store(path: &std::path::Path, text: &str) {
    let Some(dir) = path.parent() else { return };
    if let Err(error) = std::fs::create_dir_all(dir).and_then(|()| {
        glib::file_set_contents(path, text.as_bytes()).map_err(std::io::Error::other)
    }) {
        eprintln!("shell: could not save {}: {error}", path.display());
    }
}
